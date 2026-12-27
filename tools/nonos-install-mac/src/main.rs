// NONOS Operating System (AGPL-3.0-or-later)
//! nonos-install-mac: the NONOS installer for Apple silicon, run from the
//! macOS the Mac already has.
//!
//!     sudo nonos-install-mac prepare [--go-on-without-backup]
//!     sudo nonos-install-mac stage --from <release URL or directory> --sha256 <boot.bin SHA-256>
//!     sudo nonos-install-mac verify --from <release URL or directory> --sha256 <boot.bin SHA-256>
//!     sudo nonos-install-mac partition   (the partition feature)
//!     sudo nonos-install-mac uninstall [--adopt-user-record]
//!
//! `prepare` adds the NONOS volume beside macOS; macOS is then installed
//! onto it; `stage` verifies the release boot.bin and writes it with the
//! recoveryOS script; `uninstall` deletes the NONOS volumes. Every step goes
//! to ~/Library/Logs/nonos-install-mac.log as well as the terminal.

// The command line and the real Mac are not compiled into the tests, which
// drive the flows through a recorded Mac (src/tests).
#![cfg_attr(test, allow(dead_code))]

mod adopt;
mod adopt_check;
mod adopt_dropped;
mod apfs;
mod apfs_groups;
mod area;
mod boot_object;
mod boot_policy;
#[cfg(not(test))]
mod cli;
#[cfg(feature = "dev-trust")]
mod dev_trust;
mod disks;
mod files;
mod files_at;
mod firmware;
mod flow;
mod flow_firmware;
mod flow_prepare;
// Shrinking macOS container, and erasing partitions and growing it back,
// exist only in the partition build; a build without the feature carries
// no code that resizes or erases anything.
#[cfg(feature = "partition")]
mod flow_areas;
#[cfg(feature = "partition")]
mod flow_partition;
#[cfg(feature = "partition")]
mod flow_unpartition;
#[cfg(feature = "partition")]
mod flow_unrecorded;
#[cfg(feature = "partition")]
mod layout;
#[cfg(feature = "partition")]
mod preflight;

// No build that can resize macOS container, debug or release, is made
// before the partition code has been reviewed and signed off; the sign-off
// is the cfg, given by hand: RUSTFLAGS="--cfg release_partition_reviewed".
// The tests build it, as they drive only the recorded Mac (src/tests).
#[cfg(all(feature = "partition", not(test), not(release_partition_reviewed)))]
compile_error!(
    "a build with the partition feature needs --cfg release_partition_reviewed, \
     given only once the partition code is signed off"
);
mod flow_stage;
mod flow_uninstall;
mod guard;
mod mac;
mod record;
mod records;
mod recovery;
#[cfg(test)]
mod tests;
mod verify;

#[cfg(all(feature = "partition", not(test)))]
use cli::local_now;
#[cfg(not(test))]
use cli::{choose_trust, fetch, value};
#[cfg(not(test))]
use mac::{Mac, System};
#[cfg(not(test))]
use std::path::Path;

#[cfg(not(test))]
const USAGE: &str = "usage: sudo nonos-install-mac prepare [--go-on-without-backup]
       sudo nonos-install-mac stage --from <release URL or directory> --sha256 <hex> [--trackpad-firmware]
       sudo nonos-install-mac verify --from <release URL or directory> --sha256 <hex>
       sudo nonos-install-mac partition   (builds with the partition feature)
       sudo nonos-install-mac uninstall [--adopt-user-record]";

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
        Some("prepare") => flow_prepare::prepare(
            &mut mac,
            args.iter().any(|a| a == "--go-on-without-backup"),
            &record_at,
        ),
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
                    // Firmware is taken from macOS only when asked for.
                    let stage = if args.iter().any(|a| a == "--trackpad-firmware") {
                        flow_stage::stage_with_trackpad
                    } else {
                        flow_stage::stage
                    };
                    stage(&mut mac, &o, sha, &b, &trust.keys(), &made_by, &record_at).map(|_| ())
                }
                _ => Err(flow::Stop::Command("fetching boot.bin and boot.bin.sig")),
            }
        }
        Some("uninstall") => {
            let adopted = !args.iter().any(|a| a == "--adopt-user-record")
                || adopt::adopt(&mut mac, &record_at).is_ok();
            if adopted {
                flow_uninstall::uninstall(&mut mac, &record_at)
            } else {
                Err(flow::Stop::Refused(guard::Refusal::RecordsDiffer))
            }
        }
        #[cfg(feature = "partition")]
        Some("partition") => {
            let Some(now) = local_now() else {
                eprintln!("cannot read the clock or the time zone");
                std::process::exit(2);
            };
            flow_partition::partition(&mut mac, &record_at, now)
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
