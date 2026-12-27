// NONOS Operating System (AGPL-3.0-or-later)
//! The manifest and the file as the two blocks behind the boot object: eight
//! bytes of magic, the length (u64, little endian), the bytes, each block
//! eight-aligned (nonos-apple-stage1/src/carry_firmware.rs). The object
//! given comes back unchanged at the front.

use super::build_manifest::Named;
use super::trackpad::MAX_FILE;
use super::Why;

const MANIFEST: &[u8; 8] = b"NONOSFWM";
const TRACKPAD: &[u8; 8] = b"NONOSFWT";
/// The file, as the kernel names it (src/arch/aarch64/apple/pad_firmware.rs).
pub const FILE: &str = "tpmtfw-j813.bin";

/// The manifest of `file`, whose SHA-256 is `sha256` in lowercase hex, taken
/// from macOS `version` and the build that names it.
pub fn manifest(version: &str, from: &Named, file: &[u8], sha256: &str) -> Result<String, Why> {
    let word = |w: &str| {
        let plain = w.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.');
        !w.is_empty() && w.len() <= 32 && plain
    };
    if !word(version) || !word(from.build) {
        return Err("macOS gives its version in a form this installer does not know");
    }
    let len = file.len();
    Ok(format!("NONOS-FIRMWARE 1\nmacos {version} {}\nfile {sha256} {len} {FILE}\n", from.build))
}

/// `object`, then the blocks, no longer than `room` in all.
pub fn append(object: &[u8], manifest: &str, file: &[u8], room: u64) -> Result<Vec<u8>, Why> {
    if file.is_empty() || file.len() > MAX_FILE {
        return Err("the trackpad firmware is not of a size the kernel takes");
    }
    let mut out = object.to_vec();
    for (magic, block) in [(MANIFEST, manifest.as_bytes()), (TRACKPAD, file)] {
        out.resize(out.len().next_multiple_of(8), 0);
        out.extend_from_slice(magic);
        out.extend_from_slice(&(block.len() as u64).to_le_bytes());
        out.extend_from_slice(block);
    }
    if out.len() as u64 > room {
        return Err("the boot object has no room for the trackpad firmware");
    }
    Ok(out)
}
