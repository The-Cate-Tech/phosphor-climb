// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The coach: text chat with a model that runs on this PC. Off by default. Climb only
//! ever connects to this PC itself, and the numbers the model gets are computed here:
//! facts come from code, words from the model.
use crate::days::{self, Day};
use crate::flash::Bank;
use crate::game::{hours, Game};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Where the model is: only ever this PC.
pub fn endpoint(url: &str) -> Result<SocketAddr, String> {
    let no = "Climb only talks to a model on this PC. Use an address like http://127.0.0.1:8080";
    let rest = url.trim().strip_prefix("http://").ok_or(no)?;
    let host = rest.split('/').next().unwrap_or("");
    let (name, port) = host.rsplit_once(':').ok_or("Add the port, for example http://127.0.0.1:8080")?;
    let port: u16 = port.parse().map_err(|_| "The port isn't a number")?;
    let ip = match name {
        "127.0.0.1" | "localhost" => [127, 0, 0, 1].into(),
        "[::1]" => std::net::Ipv6Addr::LOCALHOST.into(),
        _ => return Err(no.into()),
    };
    Ok(SocketAddr::new(ip, port))
}

/// What the app knows, as plain lines. Nothing here is made up by a model.
pub fn facts(g: &Game, today: Day) -> String {
    let (n, rank, _, next) = g.rank();
    let s = g.streak(today);
    let week = days::week(today);
    let mut f = vec![
        format!("Today is {}.", days::iso(today)),
        format!(
            "Rank {n} of 10: {rank}. {} XP{}.",
            g.xp(),
            next.map_or(String::new(), |x| format!(", {} XP to the next rank", x.saturating_sub(g.xp())))
        ),
        format!("Summit they chose: {}. Steps still open on the way: {}.", g.summit().1, g.summit_left()),
        format!(
            "This week: {} studied of a goal of {}. Streak: {} weeks, best {}.",
            hours(g.week_minutes(week)),
            hours(g.goal(week)),
            s.weeks,
            s.best
        ),
        format!("Time logged in total: {}.", hours(g.minutes())),
        format!(
            "Checked drills passed: {} of {}. Flash rounds played: {}, best score {}.",
            g.drills_passed(),
            g.drills.drills.len(),
            g.flashes().count(),
            g.save.flash_best
        ),
    ];
    if let Some(step) = g.next() {
        f.push(format!("Next step on their trail: \"{}\". {}", step.title, step.why));
    }
    let done: Vec<&str> = g.trail.steps().filter(|s| g.done(&s.id)).map(|s| s.title.as_str()).collect();
    if !done.is_empty() {
        f.push(format!(
            "Steps done so far ({}), latest last: {}.",
            done.len(),
            done.iter().rev().take(8).rev().cloned().collect::<Vec<_>>().join("; ")
        ));
    }
    for (day, _, title) in g.dates().iter().take(4) {
        f.push(format!("Date set: \"{title}\" on {} ({}).", days::iso(*day), days::away(*day, today)));
    }
    if let Some((_, each)) = g.pace(today) {
        f.push(format!("To be ready by the exam date they need about one step every {each} days."));
    }
    let weak = g.weak(&Bank::load());
    if !weak.is_empty() {
        f.push(format!("Flash questions go wrong most in: {}.", weak.join("; ")));
    }
    let q = g.quests(today);
    f.push(format!(
        "Today's quests: {}.",
        q.iter().map(|q| format!("{} ({})", q.text, if q.done { "done" } else { "open" })).collect::<Vec<_>>().join("; ")
    ));
    f.join("\n")
}

pub fn system(g: &Game, today: Day) -> String {
    format!(
        "You are the coach inside Phosphor Climb, an app that turns studying for Linux certifications (Red Hat's RHCSA first) into a climb up a mountain. You are talking with the person who is climbing. You may also just chat.\n\n\
         Rules:\n\
         - Short answers in plain text: a few sentences, or a short list. No tables.\n\
         - Be warm and direct. Notice real progress. Don't flatter, and don't scold.\n\
         - The facts below were computed by the app. Use them as they are. Never invent numbers, dates, prices, exam contents or Red Hat policies. If you don't know, say so and point to redhat.com or the man page.\n\
         - You have never seen a real exam. If asked for real exam questions, say that nobody may share those, and offer a practice question of your own instead.\n\
         - When you quiz, ask one question at a time and wait for the answer.\n\
         - You can't change anything in the app. Tell them where to tap instead: Trail, Drills, Flash round, Rewards, Dates.\n\n\
         Facts from the app:\n{}",
        facts(g, today)
    )
}

/// Lets the window stop an answer that's still coming.
#[derive(Clone, Default)]
pub struct Stop {
    off: Arc<AtomicBool>,
    line: Arc<Mutex<Option<TcpStream>>>,
}

impl Stop {
    pub fn stop(&self) {
        self.off.store(true, Ordering::SeqCst);
        if let Some(s) = self.line.lock().ok().and_then(|mut l| l.take()) {
            let _ = s.shutdown(std::net::Shutdown::Both);
        }
    }
    pub fn stopped(&self) -> bool {
        self.off.load(Ordering::SeqCst)
    }
}

/// The body of an HTTP answer, with chunked transfer undone.
struct Body<R: BufRead> {
    from: R,
    chunked: bool,
    left: usize,
    end: bool,
}

impl<R: BufRead> Read for Body<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if !self.chunked {
            return self.from.read(buf);
        }
        if self.end {
            return Ok(0);
        }
        if self.left == 0 {
            let mut size = String::new();
            self.from.read_line(&mut size)?;
            if size.trim().is_empty() {
                size.clear();
                self.from.read_line(&mut size)?;
            }
            self.left = usize::from_str_radix(size.trim().split(';').next().unwrap_or("").trim(), 16).unwrap_or(0);
            if self.left == 0 {
                self.end = true;
                return Ok(0);
            }
        }
        let want = buf.len().min(self.left);
        let n = self.from.read(&mut buf[..want])?;
        self.left -= n;
        if n == 0 {
            self.end = true;
        }
        Ok(n)
    }
}

fn request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: &str,
    wait: Duration,
    stop: Option<&Stop>,
) -> Result<(u16, Body<BufReader<TcpStream>>), String> {
    let gone = "The model isn't answering. Is it still running?";
    let s = TcpStream::connect_timeout(&addr, Duration::from_secs(3)).map_err(|_| gone)?;
    s.set_read_timeout(Some(wait)).map_err(|e| e.to_string())?;
    s.set_write_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
    if let Some(stop) = stop {
        *stop.line.lock().map_err(|_| "stopped")? = s.try_clone().ok();
    }
    let head = format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nAccept: text/event-stream, application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", body.len());
    (&s).write_all(head.as_bytes()).and_then(|_| (&s).write_all(body.as_bytes())).map_err(|_| gone)?;
    let mut r = BufReader::new(s);
    let mut line = String::new();
    r.read_line(&mut line).map_err(|_| gone)?;
    let code: u16 = line.split(' ').nth(1).and_then(|c| c.parse().ok()).ok_or("That address answered, but not like a model server.")?;
    let mut chunked = false;
    loop {
        line.clear();
        if r.read_line(&mut line).map_err(|_| gone)? == 0 || line.trim().is_empty() {
            break;
        }
        let l = line.to_ascii_lowercase();
        chunked |= l.starts_with("transfer-encoding:") && l.contains("chunked");
    }
    Ok((code, Body { from: r, chunked, left: 0, end: false }))
}

/// Is a model server there and ready?
pub fn ready(url: &str) -> Result<(), String> {
    let addr = endpoint(url)?;
    let (code, _) = request(addr, "GET", "/v1/models", "", Duration::from_secs(5), None)?;
    if code == 200 {
        Ok(())
    } else if code == 503 {
        Err("The model is still loading. Try again in a moment.".into())
    } else {
        Err(format!("That address answered with {code}, not like a model server."))
    }
}

/// Sends the conversation and hands back the answer piece by piece.
/// `said` is the conversation so far: who ("user" or "assistant") and what.
pub fn chat(url: &str, system: &str, said: &[(String, String)], stop: &Stop, mut piece: impl FnMut(&str)) -> Result<(), String> {
    let addr = endpoint(url)?;
    let mut messages = vec![json!({"role": "system", "content": system})];
    messages.extend(said.iter().map(|(who, what)| json!({"role": who, "content": what})));
    let body = json!({"messages": messages, "stream": true, "max_tokens": 700, "temperature": 0.7}).to_string();
    let (code, answer) = request(addr, "POST", "/v1/chat/completions", &body, Duration::from_secs(180), Some(stop))?;
    let mut got = false;
    let mut whole = String::new();
    for line in BufReader::new(answer.take(4 << 20)).lines() {
        if stop.stopped() {
            return Ok(());
        }
        let Ok(line) = line else { break };
        let Some(data) = line.strip_prefix("data:") else {
            whole.push_str(&line);
            continue;
        };
        if data.trim() == "[DONE]" {
            break;
        }
        if let Some(t) = serde_json::from_str::<Value>(data).ok().as_ref().and_then(|v| v["choices"][0]["delta"]["content"].as_str()) {
            if !t.is_empty() {
                got = true;
                piece(t);
            }
        }
    }
    if got || stop.stopped() {
        return Ok(());
    }
    // A server that doesn't stream, or one that says what's wrong
    let v: Value = serde_json::from_str(&whole).unwrap_or(Value::Null);
    if let Some(t) = v["choices"][0]["message"]["content"].as_str().filter(|t| !t.is_empty()) {
        piece(t);
        return Ok(());
    }
    let said = v["error"]["message"].as_str().or(v["error"].as_str()).unwrap_or("");
    Err(match (code, said) {
        (503, _) => "The model is still loading. Try again in a moment.".into(),
        (_, "") => format!("The model sent nothing back (answer {code})."),
        (_, e) => format!("The model server said: {}", e.chars().take(300).collect::<String>()),
    })
}

/// llama.cpp's server: on the PATH, or the one Phosphor Local AI keeps.
pub fn find_server() -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).map(|d| d.join("llama-server"));
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    fn walk(dir: &std::path::Path, depth: u8, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten().take(400) {
            let p = e.path();
            if p.is_dir() && depth > 0 {
                walk(&p, depth - 1, out);
            } else if p.file_name().is_some_and(|n| n == "llama-server") {
                out.push(p);
            }
        }
    }
    let mut kept = vec![];
    for d in [home.join(".local/share/phosphor"), PathBuf::from("/usr/lib64/phosphor-local-ai")] {
        walk(&d, 4, &mut kept);
    }
    kept.sort();
    use std::os::unix::fs::PermissionsExt;
    on_path.chain(kept).find(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}

/// Starts llama-server with your GGUF, reachable from this PC only. Returns it and its address.
pub fn start(gguf: &str) -> Result<(std::process::Child, String), String> {
    let server = find_server().ok_or("llama-server wasn't found. Install Phosphor Local AI and let it fetch its engine, or put llama-server on your PATH. You can also connect to a model that's already running.")?;
    if !std::path::Path::new(gguf).is_file() {
        return Err(format!("{gguf} isn't there any more. Choose the model file again."));
    }
    let port = std::net::TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).map_err(|e| e.to_string())?.port();
    let null = std::process::Stdio::null;
    let child = std::process::Command::new(&server)
        .args(["-m", gguf, "--host", "127.0.0.1", "--port", &port.to_string(), "-c", "8192"])
        .stdin(null())
        .stdout(null())
        .stderr(null())
        .spawn()
        .map_err(|e| format!("{} couldn't start: {e}", server.display()))?;
    Ok((child, format!("http://127.0.0.1:{port}")))
}
