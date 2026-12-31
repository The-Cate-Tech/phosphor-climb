// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! "Check for updates", the suite's way: ask dnf about the Phosphor repository, only when
//! the person clicks. Checking installs nothing; installing happens in Software.
use std::process::Command;

#[derive(Debug, PartialEq)]
pub enum Update {
    Newest,
    Ready(String),
    NotFromRpm,
    Trouble(String),
}

/// PackageKit's answer. It is the service behind GNOME Software and KDE Discover and holds the
/// repository's key, so an ordinary account gets a real answer from it (the suite's rule:
/// SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages). `pkcon -p get-updates` exits with 5
/// when nothing is waiting and lists "Kind  name-version-release.arch (repository)" otherwise.
/// `None`: it couldn't be asked, so dnf gets the question.
pub fn read_packagekit(code: Option<i32>, out: &str) -> Option<Update> {
    match code {
        Some(5) => Some(Update::Newest),
        Some(0) => Some(
            out.split_whitespace()
                .find_map(|t| {
                    let v = t.strip_prefix("phosphor-climb-")?;
                    if !v.starts_with(|c: char| c.is_ascii_digit()) {
                        return None;
                    }
                    Some(Update::Ready(v.rsplit_once('.').map_or(v, |(ver, _arch)| ver).to_string()))
                })
                .unwrap_or(Update::Newest),
        ),
        _ => None,
    }
}

/// dnf's answer. Run by an ordinary account it skips a signed repository whose key isn't in
/// that account's cache and still exits with 0: that must never read as "the newest".
pub fn read(code: Option<i32>, out: &str, err: &str) -> Update {
    if err.contains("GPG") || err.contains("Ignoring repositories") {
        return Update::Trouble("Couldn\u{2019}t check from this account. Your software app shows any update.".into());
    }
    match code {
        Some(0) => Update::Newest,
        Some(100) => Update::Ready(
            out.lines().find(|l| l.starts_with("phosphor-climb")).and_then(|l| l.split_whitespace().nth(1)).unwrap_or("a newer version").to_string(),
        ),
        _ => Update::Trouble(err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("dnf couldn't check.").trim().to_string()),
    }
}

pub fn check() -> Update {
    if !Command::new("rpm").args(["-q", "phosphor-climb"]).output().is_ok_and(|o| o.status.success()) {
        return Update::NotFromRpm;
    }
    let pk = Command::new("pkcon").args(["-p", "get-updates"]).env("LC_ALL", "C").stdin(std::process::Stdio::null()).output();
    if let Some(u) = pk.ok().and_then(|o| read_packagekit(o.status.code(), &String::from_utf8_lossy(&o.stdout))) {
        return u;
    }
    let mut c = Command::new("dnf");
    c.args(["-q", "--assumeno", "check-update", "--refresh", "phosphor-climb"]).env("LC_ALL", "C");
    match c.output() {
        Ok(o) => read(o.status.code(), &String::from_utf8_lossy(&o.stdout), &String::from_utf8_lossy(&o.stderr)),
        Err(e) => Update::Trouble(e.to_string()),
    }
}

/// The software manager's updates page: Discover on KDE, GNOME Software elsewhere, whichever
/// of the two is installed.
pub fn open_software() -> bool {
    let gnome: (&str, &[&str]) = ("gnome-software", &["--mode=updates"]);
    let kde: (&str, &[&str]) = ("plasma-discover", &["--mode", "update"]);
    let on_kde = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_uppercase().contains("KDE"));
    let order = if on_kde { [kde, gnome] } else { [gnome, kde] };
    order.iter().any(|(app, args)| Command::new(app).args(*args).spawn().is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packagekits_answers_are_understood() {
        assert_eq!(read_packagekit(Some(5), "There are no updates available at this time.\n"), Some(Update::Newest));
        assert_eq!(
            read_packagekit(Some(0), "Results:\nAvailable    phosphor-climb-0.9.1-1.el10.x86_64 (phosphor)\n"),
            Some(Update::Ready("0.9.1-1.el10".into()))
        );
        assert_eq!(read_packagekit(Some(0), "Security bash-5.2-1.el10.x86_64 (baseos)\n"), Some(Update::Newest));
        assert_eq!(read_packagekit(Some(7), ""), None);
    }

    #[test]
    fn a_repository_dnf_skipped_is_never_the_newest() {
        assert!(matches!(read(Some(0), "", "Importing GPG key 0xA53D7305:\n"), Update::Trouble(_)));
        assert_eq!(read(Some(0), "", ""), Update::Newest);
    }
}
