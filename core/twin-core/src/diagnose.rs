use crate::cmd::{self, which};
use crate::config::Config;
use crate::event::{Emitter, Event, State};
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CheckResult {
    pub id: String,
    pub name: String,
    /// "local" (this machine), "peer" (the other machine) or "pair" (the link between them).
    /// These are protocol ids; show them with [`side_label`].
    pub side: String,
    pub state: State,
    pub msg: String,
    pub fixable: bool,
    /// SF Symbol name, as `item` events carry one. Older peers omit it.
    #[serde(default)]
    pub icon: String,
}

/// The one set of words both apps use for a check's side.
pub fn side_label(side: &str) -> &'static str {
    match side {
        "local" => "This machine",
        "peer" => "Other machine",
        _ => "Link",
    }
}

pub struct CheckDef {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub brew: Option<&'static str>,
    pub pacman: Option<&'static str>,
}

pub const CHECKS: &[CheckDef] = &[
    CheckDef { id: "ssh", name: "SSH", icon: "network", brew: None, pacman: Some("openssh") },
    CheckDef { id: "rsync", name: "rsync", icon: "arrow.left.arrow.right", brew: Some("rsync"), pacman: Some("rsync") },
    CheckDef { id: "git", name: "Git", icon: "arrow.triangle.branch", brew: Some("git"), pacman: Some("git") },
    CheckDef { id: "tmux", name: "tmux", icon: "terminal", brew: Some("tmux"), pacman: Some("tmux") },
    CheckDef { id: "et", name: "Eternal Terminal", icon: "bolt.horizontal", brew: Some("MisterTea/et/et"), pacman: Some("eternalterminal") },
    CheckDef { id: "atuin", name: "atuin", icon: "clock.arrow.circlepath", brew: Some("atuin"), pacman: Some("atuin") },
    CheckDef { id: "chezmoi", name: "chezmoi", icon: "doc.text", brew: Some("chezmoi"), pacman: Some("chezmoi") },
    CheckDef { id: "tmux-resurrect", name: "tmux layouts", icon: "rectangle.split.2x2", brew: None, pacman: None },
    CheckDef { id: "atuin-server", name: "atuin server", icon: "server.rack", brew: None, pacman: Some("atuin-server") },
    CheckDef { id: "claude", name: "Claude Code", icon: "sparkles", brew: None, pacman: None },
    CheckDef { id: "disk", name: "Disk space", icon: "internaldrive", brew: None, pacman: None },
    CheckDef { id: "conflicts", name: "Conflicts", icon: "exclamationmark.triangle", brew: None, pacman: None },
    CheckDef { id: "twin", name: "Twin", icon: "arrow.triangle.2.circlepath", brew: None, pacman: None },
];

fn def(id: &str) -> Option<&'static CheckDef> {
    CHECKS.iter().find(|c| c.id == id)
}

/// A check result with its name and icon taken from [`CHECKS`].
fn check(id: &str, side: &str, state: State, msg: impl Into<String>, fixable: bool) -> CheckResult {
    let d = def(id);
    CheckResult {
        id: id.into(),
        name: d.map(|d| d.name).unwrap_or(id).into(),
        side: side.into(),
        state,
        msg: msg.into(),
        fixable,
        icon: d.map(|d| d.icon).unwrap_or("questionmark.circle").into(),
    }
}

/// Tools without which nothing can sync. Everything else is a warning, not a blocker.
const REQUIRED: &[&str] = &["ssh", "rsync", "git"];

fn tool(id: &str, side: &str, ok: bool, version: String) -> CheckResult {
    let d = def(id).unwrap();
    let state = if ok { State::Ok } else if REQUIRED.contains(&id) { State::Fail } else { State::Warn };
    check(id, side, state, if ok { version } else { "not installed".into() }, !ok && (d.brew.is_some() || d.pacman.is_some()))
}

fn version_of(program: &str, flag: &str) -> String {
    cmd::run(program, &[flag], None)
        .map(|o| o.stdout.lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

fn emit_push(out: &mut Vec<CheckResult>, emitter: &dyn Emitter, r: CheckResult) {
    emitter.emit(Event::Check(r.clone()));
    out.push(r);
}

pub fn run_local(emitter: &dyn Emitter) -> Vec<CheckResult> {
    let side = "local";
    let mut out = Vec::new();
    let et_bin = if cfg!(target_os = "macos") { "et" } else { "etserver" };
    let tools: &[(&str, &str, &str)] = &[
        ("rsync", "rsync", "--version"),
        ("git", "git", "--version"),
        ("tmux", "tmux", "-V"),
        ("et", et_bin, "--version"),
        ("atuin", "atuin", "--version"),
        ("chezmoi", "chezmoi", "--version"),
    ];
    for (id, bin, flag) in tools {
        let ok = which(bin);
        let r = tool(id, side, ok, if ok { version_of(bin, flag) } else { String::new() });
        emit_push(&mut out, emitter, r);
    }
    let listening = sshd_listening();
    let ssh_msg = if listening {
        "sshd listening on port 22"
    } else if cfg!(target_os = "macos") {
        "Remote Login is off: System Settings > General > Sharing > Remote Login"
    } else {
        "sshd not running: sudo systemctl enable --now sshd"
    };
    emit_push(&mut out, emitter, check("ssh", side, if listening { State::Ok } else { State::Fail }, ssh_msg, !listening));
    let rs = crate::engines::terminal::resurrect_dir().is_some();
    let rs_msg = if rs { "tmux-resurrect saves found" } else { "tmux-resurrect not set up (optional)" };
    emit_push(&mut out, emitter, check("tmux-resurrect", side, if rs { State::Ok } else { State::Warn }, rs_msg, false));
    if cfg!(target_os = "linux") {
        // This machine is the hub, so it hosts the history server when it can.
        let (state, msg, fixable) = if crate::engines::history::server_listening() {
            (State::Ok, format!("listening on port {}", crate::engines::history::port()), false)
        } else if crate::engines::history::server_command().is_some() {
            (State::Warn, "installed; History sync starts it".to_string(), false)
        } else {
            (State::Warn, "not installed, so History uses atuin's hosted sync (optional)".to_string(), true)
        };
        emit_push(&mut out, emitter, check("atuin-server", side, state, msg, fixable));
    }
    let cl = which("claude") && crate::paths::claude_projects_dir().is_dir();
    let cl_msg = if cl { version_of("claude", "--version") } else { "claude not found or no ~/.claude/projects".into() };
    emit_push(&mut out, emitter, check("claude", side, if cl { State::Ok } else { State::Warn }, cl_msg, false));
    let free = free_bytes(&crate::paths::home());
    let disk_state = if free > 5 * 1024 * 1024 * 1024 { State::Ok } else { State::Warn };
    emit_push(&mut out, emitter, check("disk", side, disk_state, format!("{} free", human(free)), false));
    let n = count_conflicts();
    let conflicts_msg = if n == 0 { "none".to_string() } else { format!("{n} .twin-conflict files") };
    emit_push(&mut out, emitter, check("conflicts", side, if n == 0 { State::Ok } else { State::Warn }, conflicts_msg, false));
    out
}

pub fn run_all(cfg: &Config, emitter: &dyn Emitter) -> Result<Vec<CheckResult>> {
    let mut all = run_local(emitter);
    match crate::ssh::Peer::new(cfg) {
        Ok(peer) => {
            let reach = peer.reachable();
            let peer_is_mac = cfg.peer.as_ref().map(|p| p.os == "macos").unwrap_or(false);
            let msg = if reach {
                format!("connected to {}", peer.name)
            } else if peer_is_mac {
                format!("cannot reach {}: on the Mac turn on System Settings > General > Sharing > Remote Login, then check again", peer.name)
            } else {
                format!("cannot reach {}: on it run  sudo systemctl enable --now sshd  and check again", peer.name)
            };
            emit_push(&mut all, emitter, check("ssh", "pair", if reach { State::Ok } else { State::Fail }, msg, false));
            if reach {
                match peer.twin_json::<Event>(&["diagnose", "--local"]) {
                    Ok(evs) => {
                        for ev in evs {
                            if let Event::Check(mut c) = ev {
                                c.side = "peer".into();
                                if c.icon.is_empty() {
                                    c.icon = check(&c.id, "peer", State::Ok, "", false).icon;
                                }
                                emit_push(&mut all, emitter, c);
                            }
                        }
                    }
                    Err(e) => {
                        let missing = e.to_string().contains("not found") || e.to_string().contains("command not found");
                        let msg = if missing {
                            format!("twin is not on {}'s PATH for SSH sessions: install Twin there (it links ~/.local/bin/twin)", peer.name)
                        } else {
                            format!("could not run twin on {}: {}", peer.name, e)
                        };
                        emit_push(&mut all, emitter, check("twin", "peer", State::Fail, msg, false))
                    }
                }
            }
        }
        Err(_) => emit_push(&mut all, emitter, check("ssh", "pair", State::Fail, "not paired", false)),
    }
    Ok(all)
}

/// Is something accepting connections on port 22 of this machine?
pub fn sshd_listening() -> bool {
    use std::net::{SocketAddr, TcpStream};
    let addr: SocketAddr = "127.0.0.1:22".parse().unwrap();
    TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(800)).is_ok()
}

/// The command a terminal UI should run interactively (so sudo can prompt) to fix a check.
/// None means the fix is not a command: on macOS the ssh fix is a System Settings pane.
pub fn fix_command(id: &str) -> Option<Vec<String>> {
    let sv = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    if id == "ssh" {
        return if cfg!(target_os = "macos") { None } else { Some(sv(&["sudo", "systemctl", "enable", "--now", "sshd"])) };
    }
    let d = def(id)?;
    if cfg!(target_os = "macos") {
        d.brew.map(|pkg| sv(&["brew", "install", pkg]))
    } else {
        d.pacman.map(|pkg| sv(&["sudo", "pacman", "-S", "--needed", pkg]))
    }
}

pub fn fix(id: &str, emitter: &dyn Emitter) -> Result<()> {
    let d = def(id).ok_or_else(|| anyhow::anyhow!("unknown check {id}"))?;
    emitter.emit(Event::Step { id: id.into(), state: State::Running, msg: format!("installing {}", d.name) });
    let res: Result<()> = if cfg!(target_os = "macos") {
        match d.brew {
            Some(pkg) => cmd::run_ok("brew", &["install", pkg], None).map(|_| ()),
            None => bail!("no fix for {id} on macOS"),
        }
    } else {
        match d.pacman {
            Some(pkg) => cmd::run_ok("sudo", &["pacman", "-S", "--noconfirm", "--needed", pkg], None).map(|_| ()),
            None => bail!("no fix for {id} on Linux"),
        }
    };
    match res {
        Ok(()) => {
            emitter.emit(Event::Step { id: id.into(), state: State::Ok, msg: "installed".into() });
            Ok(())
        }
        Err(e) => {
            emitter.emit(Event::Step { id: id.into(), state: State::Fail, msg: e.to_string() });
            Err(e)
        }
    }
}

fn free_bytes(p: &std::path::Path) -> u64 {
    cmd::run("df", &["-k", p.to_str().unwrap_or("/")], None)
        .ok()
        .and_then(|o| {
            o.stdout
                .lines()
                .nth(1)
                .and_then(|l| l.split_whitespace().nth(3).and_then(|k| k.parse::<u64>().ok()))
        })
        .map(|k| k * 1024)
        .unwrap_or(0)
}

fn count_conflicts() -> usize {
    let mut n = 0;
    for root in [crate::paths::claude_projects_dir()] {
        if !root.is_dir() {
            continue;
        }
        for e in walkdir::WalkDir::new(root).into_iter().flatten() {
            if e.file_name().to_string_lossy().contains(".twin-conflict-") {
                n += 1;
            }
        }
    }
    n
}

pub fn human(b: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < 4 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b} B")
    } else {
        format!("{v:.1} {}", U[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn human_sizes() {
        assert_eq!(human(512), "512 B");
        assert_eq!(human(1536), "1.5 KB");
        assert_eq!(human(1_600_000_000), "1.5 GB");
    }
    #[test]
    fn every_check_carries_its_icon() {
        for c in run_local(&crate::event::NullEmitter) {
            assert!(!c.icon.is_empty() && c.icon != "questionmark.circle", "{} has no icon", c.id);
        }
        assert_eq!(check("twin", "peer", State::Fail, "x", false).icon, "arrow.triangle.2.circlepath");
    }
    #[test]
    fn check_events_from_older_peers_still_parse() {
        let old = r#"{"id":"git","name":"Git","side":"local","state":"ok","msg":"git 2","fixable":false}"#;
        let c: CheckResult = serde_json::from_str(old).unwrap();
        assert_eq!(c.icon, "");
    }
    #[test]
    fn side_labels_never_say_peer() {
        for side in ["local", "peer", "pair"] {
            assert!(!side_label(side).to_lowercase().contains("peer"));
        }
        assert_eq!(side_label("local"), "This machine");
        assert_eq!(side_label("peer"), "Other machine");
        assert_eq!(side_label("pair"), "Link");
    }
    #[test]
    fn local_run_reports_every_phase1_check() {
        let r = run_local(&crate::event::NullEmitter);
        for id in ["rsync", "git", "tmux", "ssh", "claude", "disk", "conflicts"] {
            assert!(r.iter().any(|c| c.id == id), "missing {id}");
        }
    }
}
