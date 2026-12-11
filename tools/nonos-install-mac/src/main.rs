// NONOS Operating System (AGPL-3.0-or-later)
//! nonos-install-mac: the NONOS installer for Apple silicon, run from the
//! macOS the Mac already has.
//!
//!     nonos-install-mac prepare [--go-on-without-backup]
//!     sudo nonos-install-mac stage --from <release URL or directory> --sha256 <boot.bin SHA-256>
//!     nonos-install-mac uninstall
//!
//! `prepare` adds the NONOS volume beside macOS; macOS is then installed
//! onto it; `stage` verifies the release boot.bin and writes it with the
//! recoveryOS script; `uninstall` deletes the NONOS volumes. Every step goes
//! to ~/Library/Logs/nonos-install-mac.log as well as the terminal.

mod apfs;
mod flow;
mod flow_stage;
mod guard;
mod mac;
mod record;
mod recovery;
#[cfg(test)]
mod tests;
mod verify;

use mac::{Mac, System};

const USAGE: &str = "usage: nonos-install-mac prepare [--go-on-without-backup]
       sudo nonos-install-mac stage --from <release URL or directory> --sha256 <hex>
       nonos-install-mac uninstall";

fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].as_str())
}

/// `name` from a release: fetched with curl over HTTPS, or read from a
/// directory. Nothing fetched is trusted before `verify::check`.
fn fetch(mac: &mut System, from: &str, name: &str) -> Option<Vec<u8>> {
    if from.starts_with("https://") {
        let url = format!("{}/{name}", from.trim_end_matches('/'));
        let r = mac.run(
            "curl",
            &["--fail", "--silent", "--show-error", "--location", "--proto", "=https", &url],
        );
        r.ok.then_some(r.out)
    } else if from.contains("://") {
        mac.log("a release is fetched over https only");
        None
    } else {
        let path = std::path::Path::new(from).join(name);
        let read = std::fs::read(&path).ok();
        mac.log(&format!(
            "read {}: {}",
            path.display(),
            if read.is_some() { "ok" } else { "failed" }
        ));
        read
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let home = std::env::var("SUDO_USER")
        .ok()
        .map(|u| format!("/Users/{u}"))
        .or_else(|| std::env::var("HOME").ok())
        .unwrap_or_else(|| "/tmp".into());
    let logs = format!("{home}/Library/Logs");
    let _ = std::fs::create_dir_all(&logs);
    let path = format!("{logs}/nonos-install-mac.log");
    let state = format!("{home}/Library/Application Support/NONOS");
    let _ = std::fs::create_dir_all(&state);
    let record_at = format!("{state}/install-record.txt");
    let log = std::fs::OpenOptions::new().create(true).append(true).open(&path);
    let Ok(log) = log else {
        eprintln!("cannot open the log {path}");
        std::process::exit(2);
    };
    let mut mac = System { log };
    let made_by = format!("nonos-install-mac {}", env!("CARGO_PKG_VERSION"));
    mac.log(&format!("{made_by}: {}", args.join(" ")));
    mac.log(&format!("release keys: Ed25519 fingerprint {}", verify::trust::KEY_FINGERPRINT));
    let done = match args.first().map(String::as_str) {
        Some("prepare") => {
            flow::prepare(&mut mac, args.iter().any(|a| a == "--go-on-without-backup"), &record_at)
        }
        Some("stage") => {
            let (Some(from), Some(sha)) = (value(&args, "--from"), value(&args, "--sha256")) else {
                eprintln!("{USAGE}");
                std::process::exit(2);
            };
            let object = fetch(&mut mac, from, "boot.bin");
            let bundle = fetch(&mut mac, from, "boot.bin.sig");
            match (object, bundle) {
                (Some(o), Some(b)) => {
                    let keys = verify::release_keys();
                    flow_stage::stage(&mut mac, &o, sha, &b, &keys, &made_by, &record_at)
                        .map(|_| ())
                }
                _ => Err(flow::Stop::Command("fetching boot.bin and boot.bin.sig")),
            }
        }
        Some("uninstall") => flow_stage::uninstall(&mut mac, &record_at),
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    if let Err(stop) = done {
        mac.log(&format!("stopped: {stop:?}; nothing after that step was done"));
        mac.log(&format!("the log is {path}"));
        std::process::exit(1);
    }
}
