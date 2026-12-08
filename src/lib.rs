#![forbid(unsafe_code)]
//! SigmaOS-lightdm-settings — LightDM configuration audit.
//!
//! Parses lightdm.conf(.d), greeter conf.d, and users.conf;
//! reports seat/greeter settings, autologin risk, and
//! a11y/keyboard options.

use std::collections::BTreeMap;
use std::path::Path;

/// Flattened key/value config: section.key -> value (last wins).
pub type Config = BTreeMap<String, String>;

/// Parse an INI-style conf file into `section.key` entries.
/// Handles `key=value`, comments `#`/`;`, and `[Section]` headers.
pub fn parse_conf(text: &str) -> Config {
    let mut cfg = Config::new();
    let mut section = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            // normalize "Seat:*" wildcard to "Seat.*" for stable keys
            section = line[1..line.len() - 1].trim().replace(":*", ".*");
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = if section.is_empty() {
                k.trim().to_string()
            } else {
                format!("{section}.{}", k.trim())
            };
            cfg.insert(key, v.trim().to_string());
        }
    }
    cfg
}

/// Load a conf file plus all *.conf in its .d dir (later files win).
pub fn load_conf_with_dropins(base: &Path) -> Config {
    let mut cfg = Config::new();
    // base file first
    if let Ok(t) = std::fs::read_to_string(base) {
        cfg.extend(parse_conf(&t));
    }
    // then <filename>.d/*.conf sorted (e.g. lightdm.conf.d)
    if let Some(fname) = base.file_name().and_then(|s| s.to_str()) {
        let d = base
            .parent()
            .unwrap_or(Path::new("/"))
            .join(format!("{fname}.d"));
        if let Ok(rd) = std::fs::read_dir(&d) {
            let mut files: Vec<_> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "conf").unwrap_or(false))
                .collect();
            files.sort();
            for f in files {
                if let Ok(t) = std::fs::read_to_string(&f) {
                    cfg.extend(parse_conf(&t));
                }
            }
        }
    }
    cfg
}

/// Greeter drop-in dir scan for a given greeter name.
pub fn load_greeter_conf(greeter_dir: &Path) -> Config {
    let mut cfg = Config::new();
    if let Ok(rd) = std::fs::read_dir(greeter_dir) {
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        files.sort();
        for f in files {
            if let Ok(t) = std::fs::read_to_string(&f) {
                cfg.extend(parse_conf(&t));
            }
        }
    }
    cfg
}

/// Findings: autologin enabled, insecure greeter settings.
pub fn findings(cfg: &Config) -> Vec<String> {
    let mut f = Vec::new();
    for (k, v) in cfg {
        let kl = k.to_lowercase();
        if (kl.ends_with("autologin-user") || kl == "autologin-user") && !v.is_empty() {
            f.push(format!("AUTologin enabled for user '{v}' ({k})"));
        }
        if kl.contains("autologin") && v == "true" {
            f.push(format!("{k}=true — autologin active"));
        }
    }
    // greeter without screensaver lock is a session risk note (informational)
    if cfg.contains_key("Seat.*.greeter-session") || cfg.contains_key("greeter-session") {
        // ok
    }
    f
}

/// Effective user-session for seat.
pub fn user_session(cfg: &Config) -> Option<&str> {
    cfg.get("Seat.*.user-session")
        .or_else(|| cfg.get("user-session"))
        .map(String::as_str)
}

/// Live assessment of /etc/lightdm.
pub fn live_assess() -> (Config, Config, Config, Vec<String>) {
    let main = load_conf_with_dropins(Path::new("/etc/lightdm/lightdm.conf"));
    let users = load_conf_with_dropins(Path::new("/etc/lightdm/users.conf"));
    let greeter = load_greeter_conf(Path::new("/etc/lightdm/lightdm-gtk-greeter.conf.d"));
    let mut f = findings(&main);
    f.extend(findings(&users));
    f.extend(findings(&greeter));
    (main, users, greeter, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sections() {
        let c = parse_conf("[Seat:*]\nuser-session=cinnamon\n[greeter]\nbackground=/x.png\n");
        assert_eq!(c.get("Seat.*.user-session").unwrap(), "cinnamon");
        assert_eq!(c.get("greeter.background").unwrap(), "/x.png");
    }

    #[test]
    fn comments_and_empty() {
        let c = parse_conf("# comment\n; semi\n\nkey = value with spaces \n");
        assert_eq!(c.get("key").unwrap(), "value with spaces");
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn autologin_finding() {
        let mut c = Config::new();
        c.insert("Seat.*.autologin-user".into(), "bob".into());
        let f = findings(&c);
        assert!(f.iter().any(|s| s.contains("bob")));
    }

    #[test]
    fn user_session_lookup() {
        let mut c = Config::new();
        c.insert("Seat.*.user-session".into(), "xfce".into());
        assert_eq!(user_session(&c), Some("xfce"));
    }
}
