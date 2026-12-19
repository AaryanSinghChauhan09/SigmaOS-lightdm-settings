// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use lightdm_settings::*;
use std::path::Path;

fn main() {
    let (main, users, greeter, findings) = live_assess();
    println!("main.conf keys: {}", main.len());
    println!("users.conf keys: {}", users.len());
    println!("greeter keys: {}", greeter.len());
    if let Some(s) = user_session(&main) {
        println!("user-session: {s}");
    }
    for (k, v) in greeter.iter().take(12) {
        println!("  greeter.{k} = {v}");
    }
    if findings.is_empty() {
        println!("findings: none");
    }
    for f in findings {
        println!("finding: {f}");
    }
    // also show drop-in files discovered
    let _ = Path::new("/etc/lightdm");
}
