// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Drills: a task with fresh names and numbers each time, and checks that look at the
//! practice VM over SSH. The checks only read. The tasks were written for Climb from Red
//! Hat's public list of exam objectives; they are not exam questions.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drill {
    pub id: String,
    pub title: String,
    pub xp: u32,
    pub minutes: i64,
    pub task: Vec<String>,
    pub hint: String,
    /// What it says, and the shell command that proves it
    pub checks: Vec<(String, String)>,
    /// Needs an empty disk
    #[serde(default)]
    pub disk: bool,
    /// Needs internet in the VM
    #[serde(default)]
    pub net: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drills {
    values: BTreeMap<String, Vec<String>>,
    pub drills: Vec<Drill>,
}

/// Small and repeatable (splitmix64). Good enough to pick names, not for secrets.
pub struct Dice(pub u64);
impl Dice {
    pub fn roll(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }
}

impl Drills {
    pub fn load() -> Drills {
        serde_json::from_str(include_str!("../data/drills.json")).expect("data/drills.json is checked by the tests")
    }
    pub fn get(&self, id: &str) -> Option<&Drill> {
        self.drills.iter().find(|d| d.id == id)
    }
    /// The drill with its blanks filled in. The same seed always gives the same drill.
    pub fn deal(&self, id: &str, seed: u64) -> Option<Drill> {
        let mut d = self.get(id)?.clone();
        let mut dice = Dice(id.bytes().fold(seed, |a, b| a.wrapping_mul(31).wrapping_add(b.into())));
        let mut fill: Vec<(String, String)> = self.values.iter().map(|(k, v)| (format!("{{{k}}}"), v[dice.roll(v.len())].clone())).collect();
        for k in ["{hour}", "{minute}"] {
            let v = fill.iter().find(|f| f.0 == k).map(|f| format!("{:0>2}", f.1)).unwrap_or_default();
            fill.push((k.replace('}', "2}"), v));
        }
        let put = |s: &mut String| fill.iter().for_each(|(k, v)| *s = s.replace(k, v));
        d.task.iter_mut().for_each(put);
        d.checks.iter_mut().for_each(|c| {
            put(&mut c.0);
            put(&mut c.1);
        });
        Some(d)
    }
}

/// What the VM said.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub machine: String,
    pub boot: String,
    pub os: String,
    pub spare_disks: usize,
    /// One list per drill, in the order asked
    pub passed: Vec<Vec<bool>>,
}

impl Report {
    pub fn drill_passed(&self, n: usize) -> bool {
        self.passed.get(n).is_some_and(|c| !c.is_empty() && c.iter().all(|x| *x))
    }
}

fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// The whole look at the VM as one script on standard input, so nothing is copied there.
pub fn script(drills: &[Drill]) -> String {
    let mut s = String::from(
        r#"export LC_ALL=C PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin
echo "CLIMB machine $(cat /etc/machine-id)"
echo "CLIMB boot $(cat /proc/sys/kernel/random/boot_id)"
echo "CLIMB os $(. /etc/os-release; echo "$PRETTY_NAME")"
n=0
for d in $(lsblk -dnpo NAME,TYPE,RO | awk '$2=="disk"&&$3==0{print $1}'); do
  case $d in /dev/zram*) continue;; esac
  if [ "$(lsblk -no NAME "$d" | wc -l)" = 1 ] && [ -z "$(blkid -p "$d" 2>/dev/null)" ] && [ "$(lsblk -bdno SIZE "$d")" -ge 2000000000 ]; then n=$((n+1)); fi
done
echo "CLIMB spare $n"
"#,
    );
    for (i, d) in drills.iter().enumerate() {
        for (j, (_, test)) in d.checks.iter().enumerate() {
            s.push_str(&format!(
                "if timeout 25 bash -c {} </dev/null >/dev/null 2>&1; then echo 'CLIMB yes {i} {j}'; else echo 'CLIMB no {i} {j}'; fi\n",
                quote(test)
            ));
        }
    }
    s.push_str("echo 'CLIMB end'\n");
    s
}

pub fn read_report(out: &str, drills: &[Drill]) -> Option<Report> {
    let mut r = Report { passed: drills.iter().map(|d| vec![false; d.checks.len()]).collect(), ..Report::default() };
    let mut seen = 0;
    let mut ended = false;
    for l in out.lines().filter_map(|l| l.strip_prefix("CLIMB ")) {
        let (k, v) = l.split_once(' ').unwrap_or((l, ""));
        match k {
            "machine" => r.machine = v.into(),
            "boot" => r.boot = v.into(),
            "os" => r.os = v.into(),
            "spare" => r.spare_disks = v.parse().unwrap_or(0),
            "yes" | "no" => {
                let (i, j) = v.split_once(' ')?;
                *r.passed.get_mut(i.parse::<usize>().ok()?)?.get_mut(j.parse::<usize>().ok()?)? = k == "yes";
                seen += 1;
            }
            "end" => ended = true,
            _ => {}
        }
    }
    (ended && !r.machine.is_empty() && !r.boot.is_empty() && seen == drills.iter().map(|d| d.checks.len()).sum::<usize>()).then_some(r)
}

/// `user@host`, `host`, or either with `:port`.
pub fn address(s: &str) -> Result<(String, Option<u16>), String> {
    let s = s.trim();
    let bad = || "Write the VM as user@address, for example root@192.168.122.50. Add :port if it isn't 22.".to_string();
    let (host, port) = match s.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') => (h, Some(p.parse::<u16>().ok().filter(|p| *p > 0).ok_or_else(bad)?)),
        Some(_) => return Err("Use the VM's IPv4 address or a name from ~/.ssh/config.".into()),
        None => (s, None),
    };
    let fine = |x: &str| !x.is_empty() && !x.starts_with('-') && x.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    let ok = match host.split_once('@') {
        Some((u, h)) => fine(u) && fine(h),
        None => fine(host),
    };
    if ok {
        Ok((host.to_string(), port))
    } else {
        Err(bad())
    }
}

fn explain(err: &str) -> String {
    let has = |s: &str| err.contains(s);
    let why = if has("Host key verification failed") {
        "This PC hasn't met that VM yet, or the VM was rebuilt. Connect once in a terminal with ssh and answer its question, then try again."
    } else if has("Permission denied") {
        "The VM didn't accept your SSH key. Send it once in a terminal with ssh-copy-id, then try again."
    } else if has("a password is required") || has("a terminal is required") || has("not in the sudoers") || has("may not run sudo") {
        "Climb got in, but that user can't use sudo without a password. Use root, or allow it on the VM."
    } else if has("timed out") || has("No route") || has("refused") || has("Could not resolve") {
        "The VM didn't answer. Is it running, and is the address right?"
    } else {
        "The VM couldn't be checked."
    };
    let last = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
    if last.is_empty() {
        why.into()
    } else {
        format!("{why}\n\nSSH said: {last}")
    }
}

/// Looks at the VM. Refuses to look at this PC: drills are never to be done here.
pub fn look(vm: &str, drills: &[Drill]) -> Result<Report, String> {
    let (host, port) = address(vm)?;
    let mut c = Command::new("ssh");
    c.args([
        "-T",
        "-o",
        "BatchMode=yes",
        "-o",
        "ConnectTimeout=20",
        "-o",
        "ServerAliveInterval=10",
        "-o",
        "ForwardAgent=no",
        "-o",
        "ClearAllForwardings=yes",
    ]);
    if let Some(p) = port {
        c.args(["-p", &p.to_string()]);
    }
    c.args(["--", &host, r#"if [ "$(id -u)" = 0 ]; then exec bash -s; else exec sudo -n bash -s; fi"#]);
    let mut p = c.env("LC_ALL", "C").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => "ssh isn't installed on this PC. Install openssh-clients.".to_string(),
        _ => format!("ssh couldn't start: {e}"),
    })?;
    let text = script(drills);
    let mut to = p.stdin.take().expect("piped");
    let feed = std::thread::spawn(move || {
        let _ = to.write_all(text.as_bytes());
    });
    let mut from = p.stdout.take().expect("piped").take(1 << 20);
    let mut wrong = p.stderr.take().expect("piped").take(1 << 16);
    let out = std::thread::spawn(move || {
        let mut b = vec![];
        let _ = from.read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    });
    let err = std::thread::spawn(move || {
        let mut b = vec![];
        let _ = wrong.read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    });
    let end = Instant::now() + Duration::from_secs(300);
    loop {
        match p.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(80)),
            _ => {
                let _ = p.kill();
                let _ = p.wait();
                return Err("The VM took more than five minutes to answer, so Climb stopped waiting.".into());
            }
        }
    }
    let _ = feed.join();
    let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    let r = read_report(&out, drills).ok_or_else(|| explain(&err))?;
    let here = std::fs::read_to_string("/etc/machine-id").unwrap_or_default();
    if r.machine == here.trim() {
        return Err("That's this PC, not a VM. Drills change disks, users and boot settings, so Climb only checks a separate machine.".into());
    }
    Ok(r)
}
