// NONOS Operating System (AGPL-3.0-or-later)
//! Where the trackpad image is, from the lists macOS keeps: the build manifest
//! of the restore bundle names the image for each machine
//! (AsahiLinux/asahi-installer at 0259acb983e7, src/stub.py, load_identity
//! and collect_firmware).

use super::plist::{Node, Plist, Value};
use super::Why;

/// This machine as a build identity names it: the MacBook Air M5.
pub const DEVICE_CLASS: &str = "j813ap";
pub const CHIP_ID: &str = "0x8142";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named<'t> {
    /// The image, from the restore bundle.
    pub path: &'t str,
    /// The macOS build it belongs to.
    pub build: &'t str,
}

/// `path` leads down from where it is joined, by names of plain characters.
fn leads_down(path: &str) -> bool {
    let plain = |c: u8| c.is_ascii_alphanumeric() || b"._-+,".contains(&c);
    path.len() <= 512
        && path.split('/').all(|p| !p.is_empty() && p != "." && p != ".." && p.bytes().all(plain))
}

/// The one trackpad image every identity of this machine names. An identity
/// without one, as of a recovery, is passed over; two that differ are
/// refused, since which of them macOS was installed from is not known here.
pub fn trackpad_image<'t>(manifest: &'t Plist) -> Result<Named<'t>, Why> {
    const NONE: Why = "the build manifest of macOS names no trackpad firmware for this Mac";
    let mut found: Option<Named> = None;
    let identities = manifest.root().get("BuildIdentities").and_then(|b| b.items()).ok_or(NONE)?;
    for identity in identities {
        let Some(info) = identity.get("Info").filter(|i| {
            let is = |v: Option<Value>, want: &str| {
                v.and_then(|v| v.text()).is_some_and(|t| t.eq_ignore_ascii_case(want))
            };
            is(i.get("DeviceClass"), DEVICE_CLASS) && is(identity.get("ApChipID"), CHIP_ID)
        }) else {
            continue;
        };
        let Some(entry) = identity.get("Manifest").and_then(|m| m.get("Multitouch")) else {
            continue;
        };
        let named = entry.get("Info").and_then(|i| image(&i)).ok_or(NONE)?;
        let build = info.get("BuildNumber").and_then(|b| b.text()).ok_or(NONE)?;
        let this = Named { path: named, build };
        if found.is_some_and(|f| f != this) {
            return Err("the build manifest of macOS names two trackpad images for this Mac");
        }
        found = Some(this);
    }
    found.ok_or(NONE)
}

/// The path of a firmware image macOS itself sends to a device, one no stage
/// of iBoot loads.
fn image<'t>(info: &Value<'t, '_>) -> Option<&'t str> {
    let unset = |key: &str| info.get(key).is_none_or(|v| *v.node() == Node::Bool(false));
    let ours = info.get("IsFUDFirmware").is_some_and(|v| v.is_true())
        && unset("IsLoadedByiBoot")
        && unset("IsLoadedByiBootStage1");
    info.get("Path")?.text().filter(|p| ours && p.ends_with(".im4p") && leads_down(p))
}

/// The version and build of the macOS running, of its SystemVersion.plist.
pub fn system_version<'t>(list: &'t Plist) -> Result<(&'t str, &'t str), Why> {
    let field = |key: &str| list.root().get(key).and_then(|v| v.text());
    field("ProductVersion")
        .zip(field("ProductBuildVersion"))
        .ok_or("macOS does not say its version")
}
