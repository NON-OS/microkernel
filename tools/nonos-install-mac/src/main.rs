// NONOS Operating System (AGPL-3.0-or-later)
//! nonos-install-mac: the NONOS installer for Apple silicon, run from the
//! macOS the Mac already has.
//!
//!     nonos-install-mac prepare [--go-on-without-backup]
//!     sudo nonos-install-mac stage --from <release URL or directory> --sha256 <boot.bin SHA-256>
//!     nonos-install-mac verify --from <release URL or directory> --sha256 <boot.bin SHA-256>
//!     sudo nonos-install-mac partition --data-gb <GiB>   (the partition feature)
//!     nonos-install-mac uninstall
//!
//! `prepare` adds the NONOS volume beside macOS; macOS is then installed
//! onto it; `stage` verifies the release boot.bin and writes it with the
//! recoveryOS script; `uninstall` deletes the NONOS volumes. Every step goes
//! to ~/Library/Logs/nonos-install-mac.log as well as the terminal.

// The command line and the real Mac are not compiled into the tests, which
// drive the flows through a recorded Mac (src/tests).
#![cfg_attr(test, allow(dead_code))]

mod apfs;
mod boot_object;
mod boot_policy;
#[cfg(feature = "dev-trust")]
mod dev_trust;
mod disks;
mod files;
mod files_at;
mod flow;
// Shrinking macOS container, and erasing partitions and growing it back,
// exist only in the partition build; a build without the feature carries
// no code that resizes or erases anything.
#[cfg(feature = "partition")]
mod flow_areas;
#[cfg(feature = "partition")]
mod flow_partition;
#[cfg(feature = "partition")]
mod flow_unpartition;

// A release build that can resize the container of macOS is made only once the
// partition code has been reviewed and signed off; the sign-off is the cfg,
// given by hand: RUSTFLAGS="--cfg release_partition_reviewed".
#[cfg(all(feature = "partition", not(debug_assertions), not(release_partition_reviewed)))]
compile_error!(
    "a release build with the partition feature needs --cfg release_partition_reviewed, \
     given only once the partition code is signed off"
);
mod flow_stage;
mod guard;
mod mac;
mod record;
mod records;
mod recovery;
#[cfg(test)]
mod tests;
mod verify;

#[cfg(not(test))]
use mac::{Mac, System};
#[cfg(not(test))]
use std::path::Path;

#[cfg(not(test))]
const USAGE: &str = "usage: nonos-install-mac prepare [--go-on-without-backup]
       sudo nonos-install-mac stage --from <release URL or directory> --sha256 <hex>
       nonos-install-mac verify --from <release URL or directory> --sha256 <hex>
       sudo nonos-install-mac partition --data-gb <GiB, 0 for none> (builds with the partition feature)
       nonos-install-mac uninstall";

#[cfg(not(test))]
fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].as_str())
}

#[cfg(not(test))]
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

#[cfg(not(test))]
/// The keys boot.bin is checked against: the release keys, or in a
/// development build given `--dev-trust <dir>`, those of that directory.
fn choose_trust(mac: &mut System, args: &[String]) -> verify::Trust {
    #[cfg(feature = "dev-trust")]
    {
        eprintln!("{}", dev_trust::BANNER);
        mac.log("DEVELOPMENT BUILD");
        if let Some(dir) = value(args, "--dev-trust") {
            match dev_trust::load(dir) {
                Ok(t) => return t,
                Err(why) => {
                    mac.log(&format!("--dev-trust: {why}"));
                    std::process::exit(2);
                }
            }
        }
    }
    #[cfg(not(feature = "dev-trust"))]
    if args.iter().any(|a| a == "--dev-trust") {
        mac.log(
            "this build trusts the release keys alone; --dev-trust is in development builds only",
        );
        std::process::exit(2);
    }
    verify::release_trust()
}

/// Now, in the local time of the Mac (disks.rs `local_seconds`): Time Machine
/// names its backups by local wall-clock time.
#[cfg(all(feature = "partition", not(test)))]
fn local_now() -> Option<u64> {
    let utc = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    let t = libc::time_t::try_from(utc).ok()?;
    // SAFETY: an all-zero tm is a valid value for localtime_r to fill.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: `t` and `tm` are live locals; localtime_r is reentrant and
    // writes only `tm`, returning null on failure, which is checked.
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    Some(disks::local_seconds(utc, tm.tm_gmtoff))
}

#[cfg(not(test))]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let home = std::env::var("SUDO_USER")
        .ok()
        .map(|u| format!("/Users/{u}"))
        .or_else(|| std::env::var("HOME").ok())
        .unwrap_or_else(|| "/tmp".into());
    let logs = format!("{home}/Library/Logs");
    let path = format!("{logs}/nonos-install-mac.log");
    let state = format!("{home}/Library/Application Support/NONOS");
    let record_at = format!("{state}/install-record.txt");
    // Run as root under sudo, into the Library of the user: no link is followed.
    // Under sudo, what is made in the home of the person is theirs, not that of root.
    let id = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u32>().ok());
    let owner = id("SUDO_UID").zip(id("SUDO_GID"));
    let dirs =
        files::make_dir(Path::new(&logs), owner) && files::make_dir(Path::new(&state), owner);
    let Some(log) = files::append(Path::new(&path), owner).filter(|_| dirs) else {
        eprintln!("cannot open the log {path} or the record's folder, or a link is on the way");
        std::process::exit(2);
    };
    let mut mac = System { log, home: home.clone(), owner };
    let made_by = format!("nonos-install-mac {}", env!("CARGO_PKG_VERSION"));
    mac.log(&format!("{made_by}: {}", args.join(" ")));
    let trust = choose_trust(&mut mac, &args);
    mac.log(&format!("boot.bin is checked against {}", trust.source));
    let done = match args.first().map(String::as_str) {
        Some("prepare") => {
            flow::prepare(&mut mac, args.iter().any(|a| a == "--go-on-without-backup"), &record_at)
        }
        Some(cmd @ ("stage" | "verify")) => {
            let (Some(from), Some(sha)) = (value(&args, "--from"), value(&args, "--sha256")) else {
                eprintln!("{USAGE}");
                std::process::exit(2);
            };
            let object = fetch(&mut mac, from, "boot.bin");
            let bundle = fetch(&mut mac, from, "boot.bin.sig");
            match (object, bundle, cmd) {
                (Some(o), Some(b), "verify") => {
                    let r = verify::check(&o, sha, &b, &trust.keys()).map_err(flow::Stop::Verify);
                    r.map(|()| mac.log("boot.bin: SHA-256 and both signatures hold"))
                }
                (Some(o), Some(b), _) => {
                    flow_stage::stage(&mut mac, &o, sha, &b, &trust.keys(), &made_by, &record_at)
                        .map(|_| ())
                }
                _ => Err(flow::Stop::Command("fetching boot.bin and boot.bin.sig")),
            }
        }
        Some("uninstall") => flow_stage::uninstall(&mut mac, &record_at),
        #[cfg(feature = "partition")]
        Some("partition") => {
            let gib = value(&args, "--data-gb").and_then(|g| g.parse::<u64>().ok());
            let Some(data) = gib.and_then(|g| g.checked_mul(1 << 30)) else {
                eprintln!("{USAGE}");
                std::process::exit(2);
            };
            let Some(now) = local_now() else {
                eprintln!("cannot read the clock or the time zone");
                std::process::exit(2);
            };
            flow_partition::partition(&mut mac, data, &record_at, now)
        }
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
