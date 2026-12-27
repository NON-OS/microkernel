// NONOS Operating System (AGPL-3.0-or-later)
//! The trackpad firmware taken from the macOS running, for `stage` when
//! asked to. macOS is only read: one `diskutil info`, one `sysctl` and three
//! files, never through a link; nothing is mounted. Whatever does not hold is
//! said in one line and the install goes on without a trackpad.

use crate::apfs::{info, Container, Info};
use crate::firmware::build_manifest::{system_version, trackpad_image};
use crate::firmware::plist::Plist;
use crate::firmware::{blocks, im4p, trackpad, Why};
use crate::mac::Mac;
use crate::verify::sha256_hex;

/// The one Mac whose trackpad is known (docs/apple/firmware.md).
const MODEL: &str = "Mac17,3";
/// The restore bundle in the folder of the volume group on Preboot, where
/// macOS 26.6 has it on the M5. The boot caches, where the Asahi installer
/// looks for its name, do not name it there.
const RESTORE: &str = "restore";
const SYSTEM_VERSION: &str = "/System/Library/CoreServices/SystemVersion.plist";
/// The longest of each file read: a small list, a build manifest, an image.
const MAX_LIST: usize = 1 << 20;
const MAX_MANIFEST: usize = 32 << 20;
const MAX_IMAGE: usize = 4 << 20;

/// `object`, already verified, with the firmware blocks behind it, no longer
/// than `room`; None, having said why, when macOS gives none.
pub fn carry<M: Mac>(
    mac: &mut M,
    object: &[u8],
    running: &Info,
    containers: &[Container],
    room: u64,
) -> Option<Vec<u8>> {
    match take(mac, object, running, containers, room) {
        Ok(longer) => Some(longer),
        Err(why) => {
            mac.log(&format!("no trackpad firmware: {why}. NONOS installs without a trackpad."));
            None
        }
    }
}

fn take<M: Mac>(
    mac: &mut M,
    object: &[u8],
    running: &Info,
    containers: &[Container],
    room: u64,
) -> Result<Vec<u8>, Why> {
    let model = mac.run("sysctl", &["-n", "hw.model"]);
    if !model.ok || model.out.trim_ascii() != MODEL.as_bytes() {
        return Err("this Mac is not the MacBook Air M5");
    }
    let restore = restore_folder(mac, running, containers)?;
    let version = read(mac, SYSTEM_VERSION, MAX_LIST, "the version of macOS cannot be read")?;
    let version = Plist::parse(&version)?;
    let (version, build) = system_version(&version)?;
    let at = format!("{restore}/BuildManifest.plist");
    let list = read(mac, &at, MAX_MANIFEST, "the build manifest of macOS cannot be read")?;
    let list = Plist::parse(&list)?;
    let named = trackpad_image(&list)?;
    if named.build != build {
        return Err("the restore bundle on Preboot is of another build than the macOS running");
    }
    let image = mac
        .read_at_most(&format!("{restore}/{}", named.path), MAX_IMAGE)
        .ok_or("the trackpad image of macOS cannot be read")?;
    let file = trackpad::file(im4p::parse(&image)?)?;
    let sha256 = sha256_hex(&file);
    let manifest = blocks::manifest(version, &named, &file, &sha256)?;
    let longer = blocks::append(object, &manifest, &file, room)?;
    mac.log(&format!(
        "trackpad firmware of macOS {version} ({build}): {}, {} bytes, SHA-256 {sha256}",
        blocks::FILE,
        file.len()
    ));
    mac.log("it goes behind the verified boot.bin; no release signature covers it");
    Ok(longer)
}

/// The restore bundle of the macOS running, on the Preboot volume of its
/// container where macOS has it mounted.
fn restore_folder<M: Mac>(
    mac: &mut M,
    running: &Info,
    containers: &[Container],
) -> Result<String, Why> {
    const NONE: Why = "the Preboot volume of macOS is not mounted";
    let of_macos = containers.iter().filter(|c| c.reference == running.container);
    let mut preboot =
        of_macos.flat_map(|c| &c.volumes).filter(|v| v.roles.iter().any(|r| r == "Preboot"));
    let (Some(volume), None) = (preboot.next(), preboot.next()) else { return Err(NONE) };
    let said = mac.run("diskutil", &["info", "-plist", &volume.device]);
    let mount = info(&said.out).ok().filter(|_| said.ok).and_then(|i| i.mount).ok_or(NONE)?;
    let group = running.group.as_deref().ok_or(NONE)?;
    Ok(format!("{mount}/{group}/{RESTORE}"))
}

fn read<M: Mac>(mac: &mut M, path: &str, most: usize, why: Why) -> Result<String, Why> {
    mac.read_at_most(path, most).and_then(|b| String::from_utf8(b).ok()).ok_or(why)
}
