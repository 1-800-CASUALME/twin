//! Shell history through atuin, with the sync server self-hosted on the hub.
//!
//! atuin 18.x ships the server as its own `atuin-server` binary (on Arch, the `atuin-server`
//! package); older builds ran it as `atuin server`. Either works. When the hub has neither,
//! both machines use atuin's hosted sync, which is end-to-end encrypted.
//!
//! The server listens on the LAN so the other machine can reach it. Registration is opened only
//! while Twin creates its one account, then closed again, so nobody else on the network can sign
//! up on your hub.
use super::Engine;
use crate::cmd::{self, path_of, run, run_ok, which};
use crate::config::Config;
use crate::event::{Emitter, Event, State};
use crate::paths;
use crate::ssh::{shell_quote, Peer};
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const DEFAULT_PORT: u16 = 8888;
pub const HOSTED: &str = "https://api.atuin.sh";
/// `Account::server` for an account on the hub's own server.
const SELF_HOSTED: &str = "self-hosted";
const UNIT: &str = "atuin-server.service";

/// The port the hub's server listens on. `TWIN_ATUIN_PORT` overrides it (used by tests).
pub fn port() -> u16 {
    std::env::var("TWIN_ATUIN_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT)
}

/// The command that runs atuin's sync server on this machine, if it has one.
pub fn server_command() -> Option<Vec<String>> {
    if let Some(p) = path_of("atuin-server") {
        return Some(vec![p, "start".into()]);
    }
    let atuin = path_of("atuin")?;
    let has_subcommand = run(&atuin, &["server", "--help"], None).map(|o| o.status == 0).unwrap_or(false);
    has_subcommand.then(|| vec![atuin, "server".into(), "start".into()])
}

/// The same question asked on the other machine, as one shell line.
const PEER_HAS_SERVER: &str = "command -v atuin-server >/dev/null 2>&1 || atuin server --help >/dev/null 2>&1";

/// Is something accepting connections on this machine's history port?
pub fn server_listening() -> bool {
    use std::net::{SocketAddr, TcpStream};
    let addr = SocketAddr::from(([127, 0, 0, 1], port()));
    TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_ok()
}

fn wait_for_server(up: bool, timeout: Duration) -> bool {
    let start = std::time::Instant::now();
    while start.elapsed() < timeout {
        if server_listening() == up {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    server_listening() == up
}

/// Where atuin reads `name` (`config.toml` or `server.toml`), in atuin's own order:
/// `$ATUIN_CONFIG_DIR`, then `$ATUIN_HOME`, then `~/.atuin` if the file is already there, then
/// `$XDG_CONFIG_HOME/atuin` (`~/.config/atuin`). Older atuin releases only read the last one, and
/// newer ones still fall back to it, so a file Twin creates goes there.
pub fn atuin_config_path(name: &str) -> PathBuf {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    if let Some(d) = var("ATUIN_CONFIG_DIR") {
        return PathBuf::from(d).join(name);
    }
    if let Some(d) = var("ATUIN_HOME").filter(|d| Path::new(d).is_absolute()) {
        return PathBuf::from(d).join(name);
    }
    let home = paths::home();
    let current = home.join(".atuin").join(name);
    if current.exists() {
        return current;
    }
    var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config")).join("atuin").join(name)
}

/// Set top-level TOML keys in a config file's text without touching the rest of it.
///
/// Old lines for these keys are removed wherever they are, and the new ones go at the very top:
/// a key appended after a `[table]` header would belong to that table, not the root, and atuin's
/// default config ends with a `[sync]` table.
pub fn set_root_keys(text: &str, keys: &[(&str, String)]) -> String {
    let is_key = |line: &str, key: &str| {
        line.trim_start().strip_prefix(key).map(|rest| rest.trim_start().starts_with('=')).unwrap_or(false)
    };
    let kept: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("# Twin:"))
        .filter(|l| !keys.iter().any(|(k, _)| is_key(l, k)))
        .collect();
    let mut out = String::from("# Twin: sync settings (keep these above any [table])\n");
    for (k, v) in keys {
        out.push_str(&format!("{k} = {v}\n"));
    }
    let rest = kept.join("\n");
    let rest = rest.trim_start_matches('\n');
    if !rest.is_empty() {
        out.push('\n');
        out.push_str(rest);
        out.push('\n');
    }
    out
}

fn toml_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub username: String,
    pub password: String,
    pub key: String,
    /// `self-hosted` or the hosted URL. Empty in accounts saved by Twin 0.1.
    #[serde(default)]
    pub server: String,
}

fn account_file() -> PathBuf {
    paths::state_dir().join("atuin.json")
}

pub fn account() -> Option<Account> {
    std::fs::read_to_string(account_file()).ok().and_then(|s| serde_json::from_str(&s).ok())
}

fn save_account(a: &Account) -> Result<()> {
    std::fs::create_dir_all(paths::state_dir())?;
    let f = account_file();
    std::fs::write(&f, serde_json::to_string_pretty(a)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn random_hex(bytes: usize) -> String {
    use std::io::Read;
    let mut buf = vec![0u8; bytes];
    if std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut buf)).is_err() {
        use sha2::{Digest, Sha256};
        let seed = format!("{}{:?}", std::process::id(), std::time::SystemTime::now());
        buf = Sha256::digest(seed.as_bytes())[..bytes.min(32)].to_vec();
    }
    hex::encode(buf)
}

/// atuin usernames allow letters, digits and hyphens. On the hosted server they are global, so
/// a plain login name like "asim" is probably taken: add a random suffix there.
pub fn username_for(login: &str, hosted: bool) -> String {
    let base: String = login.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    let base = if base.trim_matches('-').is_empty() { "twin".to_string() } else { base.trim_matches('-').to_string() };
    if hosted {
        format!("{base}-twin-{}", random_hex(3))
    } else {
        base
    }
}

/// The text of a fresh server.toml.
fn server_toml(open_registration: bool) -> String {
    let db = paths::home().join(".local/share/atuin/server.db");
    format!(
        "# Twin: atuin sync server on this machine (the hub)\nhost = \"0.0.0.0\"\nport = {}\nopen_registration = {open_registration}\ndb_uri = {}\n",
        port(),
        toml_string(&format!("sqlite://{}", db.display()))
    )
}

fn systemd_user_available() -> bool {
    if std::env::var("TWIN_NO_SYSTEMD").map(|v| !v.is_empty()).unwrap_or(false) || !cfg!(target_os = "linux") {
        return false;
    }
    run("systemctl", &["--user", "show-environment"], None).map(|o| o.status == 0).unwrap_or(false)
}

fn pid_file() -> PathBuf {
    paths::state_dir().join("atuin-server.pid")
}

/// Stop a server Twin started without systemd, if one is running.
pub fn stop_detached_server() {
    if let Ok(pid) = std::fs::read_to_string(pid_file()) {
        let pid = pid.trim();
        if !pid.is_empty() && pid.chars().all(|c| c.is_ascii_digit()) {
            let _ = run("kill", &[pid], None);
            wait_for_server(false, Duration::from_secs(5));
        }
        let _ = std::fs::remove_file(pid_file());
    }
}

/// Run the server: as a systemd user service where there is one (the usual Omarchy case),
/// otherwise as a detached process with a pid file.
fn run_server(command: &[String], restart: bool) -> Result<String> {
    let line = command.join(" ");
    if systemd_user_available() {
        let unit_dir = paths::home().join(".config/systemd/user");
        std::fs::create_dir_all(&unit_dir)?;
        let unit = format!("[Unit]\nDescription=atuin sync server (Twin)\nAfter=network.target\n\n[Service]\nExecStart={line}\nRestart=on-failure\n\n[Install]\nWantedBy=default.target\n");
        let path = unit_dir.join(UNIT);
        let changed = std::fs::read_to_string(&path).map(|s| s != unit).unwrap_or(true);
        if changed {
            std::fs::write(&path, unit)?;
            run_ok("systemctl", &["--user", "daemon-reload"], None)?;
        }
        run_ok("systemctl", &["--user", "enable", "--now", UNIT], None)?;
        if restart || changed {
            run_ok("systemctl", &["--user", "restart", UNIT], None)?;
        }
        if !wait_for_server(true, Duration::from_secs(15)) {
            bail!("atuin-server did not start: see  journalctl --user -u {UNIT}");
        }
        return Ok(format!("atuin-server runs as a systemd user service on port {}", port()));
    }
    if restart {
        stop_detached_server();
    }
    if !server_listening() {
        std::fs::create_dir_all(paths::log_dir())?;
        let log = paths::log_dir().join("atuin-server.log");
        let quoted: Vec<String> = command.iter().map(|a| shell_quote(a)).collect();
        let script = format!("nohup {} >>{} 2>&1 </dev/null & echo $!", quoted.join(" "), shell_quote(&log.to_string_lossy()));
        let pid = run_ok("sh", &["-c", &script], None)?.trim().to_string();
        std::fs::create_dir_all(paths::state_dir())?;
        std::fs::write(pid_file(), &pid)?;
        if !wait_for_server(true, Duration::from_secs(15)) {
            bail!("atuin-server did not start: see {}", log.display());
        }
    }
    Ok(format!("atuin-server running on port {}", port()))
}

/// Write the hub's server config and make sure the server runs with it.
/// `open_registration` is true only while Twin registers its account.
fn setup_server_here(open_registration: bool) -> Result<String> {
    let Some(command) = server_command() else {
        bail!("atuin-server is not installed here (on Arch: sudo pacman -S atuin-server)");
    };
    let path = atuin_config_path("server.toml");
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::create_dir_all(paths::home().join(".local/share/atuin"))?;
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let new = if old.trim().is_empty() {
        server_toml(open_registration)
    } else {
        set_root_keys(&old, &[("open_registration", open_registration.to_string())])
    };
    let changed = new != old;
    if changed {
        std::fs::write(&path, &new)?;
    }
    run_server(&command, changed && !old.is_empty())
}

fn write_client_config(sync_address: &str) -> Result<()> {
    let p = atuin_config_path("config.toml");
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let new = set_root_keys(
        &old,
        &[
            ("sync_address", toml_string(sync_address)),
            ("auto_sync", "true".into()),
            ("sync_frequency", toml_string("5m")),
        ],
    );
    if new != old {
        std::fs::write(&p, new)?;
    }
    Ok(())
}

/// Is atuin on this machine logged in as `username`?
fn logged_in_as(username: &str) -> bool {
    run("atuin", &["status"], None).map(|o| o.status == 0 && o.stdout.contains(username)).unwrap_or(false)
}

/// Log this machine's atuin into `a`, replacing any other session.
fn login_here(a: &Account) -> Result<()> {
    if logged_in_as(&a.username) {
        return Ok(());
    }
    cmd::redact(&a.password);
    cmd::redact(&a.key);
    let _ = run("atuin", &["logout"], None);
    run_ok("atuin", &["login", "-u", &a.username, "-p", &a.password, "-k", &a.key], None)?;
    Ok(())
}

fn import_once() {
    let marker = paths::state_dir().join("atuin-imported");
    if !marker.exists() {
        let _ = run("atuin", &["import", "auto"], None);
        let _ = std::fs::create_dir_all(paths::state_dir());
        let _ = std::fs::write(&marker, "");
    }
}

pub struct HistoryEngine;

impl HistoryEngine {
    /// Open or close registration on the hub, wherever the hub is.
    fn hub_registration(&self, i_am_hub: bool, peer: &Peer, open: bool) -> Result<String> {
        if i_am_hub {
            return setup_server_here(open);
        }
        let flag = if open { "open" } else { "closed" };
        let o = peer.sh(&format!("twin atuin-server-setup --registration {flag}"))?;
        if o.status != 0 {
            bail!("server setup on {} failed: {}", peer.name, o.stderr.trim());
        }
        Ok(format!("server on {}", peer.name))
    }
}

impl Engine for HistoryEngine {
    fn id(&self) -> &'static str {
        "history"
    }
    fn sync(&self, cfg: &Config, peer: &Peer, _members: &[String], emitter: &dyn Emitter) -> Result<()> {
        let id = "history";
        let step = |id: String, state: State, msg: String| emitter.emit(Event::Step { id, state, msg });
        step(id.into(), State::Running, "atuin".into());
        if !which("atuin") {
            step(id.into(), State::Warn, "atuin is not installed here (Fix it on the Diagnose screen)".into());
            return Ok(());
        }
        if !peer.sh("command -v atuin >/dev/null").map(|o| o.status == 0).unwrap_or(false) {
            step(id.into(), State::Warn, format!("atuin is not installed on {}", peer.name));
            return Ok(());
        }
        let peer_cfg = cfg.peer.as_ref().expect("Peer::new checked the pairing");
        let i_am_hub = !peer_cfg.hub;
        let hub_name = if i_am_hub { "this machine".to_string() } else { peer.name.clone() };

        // 1. A server on the hub if it can run one; otherwise atuin's hosted sync.
        let hub_capable = if i_am_hub { server_command().is_some() } else { peer.sh(PEER_HAS_SERVER).map(|o| o.status == 0).unwrap_or(false) };
        let usable = account().filter(|a| a.server.is_empty() || a.server == if hub_capable { SELF_HOSTED } else { HOSTED });
        let mut self_hosted = hub_capable;
        if hub_capable {
            // Registration stays open only while Twin has no account on this server yet.
            match self.hub_registration(i_am_hub, peer, usable.is_none()) {
                Ok(msg) => step(format!("{id}:server"), State::Ok, msg),
                Err(e) => {
                    step(format!("{id}:server"), State::Warn, format!("{e:#}; using {HOSTED} instead"));
                    self_hosted = false;
                }
            }
        } else {
            step(
                format!("{id}:server"),
                State::Warn,
                format!("{hub_name} has no atuin-server, so history uses {HOSTED} (still end-to-end encrypted)"),
            );
        }
        let server = if self_hosted { SELF_HOSTED } else { HOSTED };

        // 2. Client config on both machines, pointing at the hub or the hosted server.
        let port = port();
        let (here, there) = if !self_hosted {
            (HOSTED.to_string(), HOSTED.to_string())
        } else if i_am_hub {
            // "peer" is resolved on the other machine to the hub's address from its own config.
            (format!("http://127.0.0.1:{port}"), "peer".to_string())
        } else {
            (format!("http://{}:{port}", peer_cfg.addr), format!("http://127.0.0.1:{port}"))
        };
        write_client_config(&here)?;
        let o = peer.sh(&format!("twin atuin-client-config -- {}", shell_quote(&there)))?;
        if o.status != 0 {
            step(id.into(), State::Warn, format!("could not point atuin on {} at the server: {}", peer.name, o.stderr.trim()));
            return Ok(());
        }
        if std::env::var("TWIN_ATUIN_DRY").is_ok() {
            step(id.into(), State::Ok, format!("configs written (dry): here {here}, there {there}"));
            return Ok(());
        }

        // 3. One account, registered from here, its key shared with the other machine.
        let mut existing = None;
        if let Some(mut a) = account().filter(|a| a.server.is_empty() || a.server == server) {
            match login_here(&a) {
                Ok(()) => {
                    if a.server.is_empty() {
                        a.server = server.to_string();
                        save_account(&a)?;
                    }
                    existing = Some(a);
                }
                // Twin 0.1 didn't record the server. An account it made on the hosted server
                // won't log in to the hub's, so make a new one there instead.
                Err(_) if a.server.is_empty() => {}
                Err(e) => {
                    step(format!("{id}:account"), State::Warn, format!("{e:#}"));
                    return Ok(());
                }
            }
        }
        let acct = match existing {
            Some(a) => a,
            None => {
                if self_hosted && usable.is_some() {
                    // Step 1 closed registration, expecting the saved account to work.
                    if let Err(e) = self.hub_registration(i_am_hub, peer, true) {
                        step(format!("{id}:server"), State::Warn, format!("{e:#}"));
                        return Ok(());
                    }
                }
                let login = std::env::var("USER").unwrap_or_default();
                let password = random_hex(16);
                cmd::redact(&password);
                // The plain name first; if the hub already has it (an account file lost since),
                // a suffixed one.
                let mut names = vec![username_for(&login, !self_hosted)];
                if self_hosted {
                    names.push(format!("{}-{}", names[0], random_hex(3)));
                }
                let mut reg = None;
                let mut username = String::new();
                for name in names {
                    // `register` does nothing while another session is active, so end it first.
                    let _ = run("atuin", &["logout"], None);
                    let email = format!("{name}@twin.invalid");
                    let o = run("atuin", &["register", "-u", &name, "-p", &password, "-e", &email], None)?;
                    let ok = o.status == 0 && logged_in_as(&name);
                    reg = Some(o);
                    username = name;
                    if ok {
                        break;
                    }
                }
                let reg = reg.expect("at least one name");
                let registered = reg.status == 0 && logged_in_as(&username);
                let mut a = None;
                if registered {
                    let key = run_ok("atuin", &["key"], None)?.trim().to_string();
                    cmd::redact(&key);
                    let acct = Account { username, password, key, server: server.to_string() };
                    save_account(&acct)?;
                    a = Some(acct);
                }
                if self_hosted {
                    match self.hub_registration(i_am_hub, peer, false) {
                        Ok(_) => step(format!("{id}:server"), State::Ok, format!("registration closed on {hub_name}")),
                        Err(e) => step(format!("{id}:server"), State::Warn, format!("could not close registration: {e:#}")),
                    }
                }
                match a {
                    Some(a) => a,
                    None => {
                        let why = if reg.stderr.trim().is_empty() { reg.stdout.trim() } else { reg.stderr.trim() };
                        step(format!("{id}:account"), State::Warn, format!("atuin register failed: {why}"));
                        return Ok(());
                    }
                }
            }
        };
        cmd::redact(&acct.password);
        cmd::redact(&acct.key);
        let json = serde_json::to_string(&acct)?;
        let o = peer.sh(&format!("printf %s {} | twin atuin-login", shell_quote(&json)))?;
        let (state, msg) = if o.status == 0 {
            (State::Ok, format!("{} logged in on {}", acct.username, peer.name))
        } else {
            (State::Warn, format!("login on {} failed: {}", peer.name, o.stderr.trim()))
        };
        step(format!("{id}:account"), state, msg);

        // 4. Import existing history once, then sync both machines.
        import_once();
        let here = run("atuin", &["sync"], None)?;
        let there = peer.sh("atuin sync")?;
        let ok = here.status == 0 && there.status == 0;
        let mut msg = if here.status == 0 { "synced here".to_string() } else { format!("sync failed here: {}", here.stderr.trim()) };
        if there.status == 0 {
            msg.push_str(&format!(" and on {}", peer.name));
        } else {
            msg.push_str(&format!(", failed on {}: {}", peer.name, there.stderr.trim()));
        }
        msg.push_str(match (self_hosted, i_am_hub) {
            (true, true) => ", through this machine's server",
            (true, false) => ", through its server",
            (false, _) => ", through atuin's hosted sync",
        });
        step(id.into(), if ok { State::Ok } else { State::Warn }, msg);
        Ok(())
    }
}

/// Other-machine helper: log in with the shared account (JSON on stdin) and import history once.
pub fn login_from_json(json: &str) -> Result<()> {
    let a: Account = serde_json::from_str(json)?;
    save_account(&a)?;
    login_here(&a)?;
    import_once();
    Ok(())
}

pub fn server_setup(open_registration: bool) -> Result<String> {
    setup_server_here(open_registration)
}

pub fn client_config(sync_address: &str) -> Result<()> {
    let addr = if sync_address == "peer" {
        let cfg = Config::load()?;
        let a = cfg.peer.as_ref().map(|p| p.addr.clone()).unwrap_or("127.0.0.1".into());
        format!("http://{a}:{}", port())
    } else {
        sync_address.to_string()
    };
    write_client_config(&addr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_keys_go_above_tables_and_replace_old_ones() {
        let atuin_default = "# atuin config\nstyle = \"compact\"\nsync_address = \"https://api.atuin.sh\"\n\n[sync]\nrecords = true\n";
        let out = set_root_keys(atuin_default, &[("sync_address", toml_string("http://10.0.0.2:8888")), ("auto_sync", "true".into())]);
        let parsed: toml::Table = toml::from_str(&out).unwrap();
        assert_eq!(parsed["sync_address"].as_str(), Some("http://10.0.0.2:8888"));
        assert_eq!(parsed["auto_sync"].as_bool(), Some(true));
        assert_eq!(parsed["style"].as_str(), Some("compact"));
        assert_eq!(parsed["sync"]["records"].as_bool(), Some(true));
        assert!(parsed["sync"].get("sync_address").is_none());
        assert_eq!(out.matches("sync_address").count(), 1);
    }

    #[test]
    fn root_keys_repair_a_key_stranded_in_a_table() {
        // What Twin 0.1 wrote when atuin's config ended with [sync].
        let broken = "[sync]\nrecords = true\nsync_address = \"http://10.0.0.2:8888\"\nauto_sync = true\n";
        let out = set_root_keys(broken, &[("sync_address", toml_string("http://10.0.0.3:8888")), ("auto_sync", "true".into())]);
        let parsed: toml::Table = toml::from_str(&out).unwrap();
        assert_eq!(parsed["sync_address"].as_str(), Some("http://10.0.0.3:8888"));
        assert!(parsed["sync"].get("sync_address").is_none());
    }

    #[test]
    fn root_keys_are_idempotent_and_keep_similar_keys() {
        let once = set_root_keys("sync_address_extra = 1\n", &[("sync_address", toml_string("x"))]);
        assert_eq!(set_root_keys(&once, &[("sync_address", toml_string("x"))]), once);
        assert!(once.contains("sync_address_extra = 1"));
    }

    #[test]
    fn server_toml_parses_and_listens_on_the_lan() {
        let parsed: toml::Table = toml::from_str(&server_toml(false)).unwrap();
        assert_eq!(parsed["host"].as_str(), Some("0.0.0.0"));
        assert_eq!(parsed["open_registration"].as_bool(), Some(false));
        assert!(parsed["db_uri"].as_str().unwrap().starts_with("sqlite:///"));
        let reopened = set_root_keys(&server_toml(false), &[("open_registration", "true".into())]);
        let parsed: toml::Table = toml::from_str(&reopened).unwrap();
        assert_eq!(parsed["open_registration"].as_bool(), Some(true));
        assert_eq!(parsed["host"].as_str(), Some("0.0.0.0"));
    }

    #[test]
    fn usernames_are_valid_for_atuin() {
        let valid = |u: &str| !u.is_empty() && u.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        assert_eq!(username_for("Asim", false), "asim");
        assert_eq!(username_for("", false), "twin");
        assert_eq!(username_for("a.b_c", false), "abc");
        let hosted = username_for("asim", true);
        assert!(hosted.starts_with("asim-twin-") && hosted.len() == "asim-twin-".len() + 6 && valid(&hosted));
        assert_ne!(username_for("asim", true), hosted);
    }

    #[test]
    fn accounts_from_twin_0_1_still_load() {
        let a: Account = serde_json::from_str(r#"{"username":"u","password":"p","key":"k"}"#).unwrap();
        assert_eq!(a.server, "");
    }
}
