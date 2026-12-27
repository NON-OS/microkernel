// NONOS Operating System (AGPL-3.0-or-later)
//! The lists of macOS from any text, and a good build manifest with bytes of
//! it changed: nothing panics, and a path taken never leads up or out of the
//! folder it is joined to.

#![no_main]

use apple_stage1_proofs::firmware_made::*;
use apple_stage1_proofs::installer_firmware::build_manifest::{
    system_version as version_of, trackpad_image,
};
use apple_stage1_proofs::installer_firmware::plist::Plist;
use libfuzzer_sys::fuzz_target;

fn leads_down(path: &str) {
    assert!(!path.is_empty() && !path.starts_with('/') && !path.contains('\0'));
    assert!(path.split('/').all(|p| !p.is_empty() && p != "." && p != ".."));
}

fn check(text: &str) {
    let Ok(list) = Plist::parse(text) else { return };
    if let Ok(named) = trackpad_image(&list) {
        leads_down(named.path);
        assert!(named.path.ends_with(".im4p"));
    }
    let _ = version_of(&list);
}

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else { return };
    check(text);
    check(&build_manifest(&[identity("j813ap", "0x8142", "25G72", Some((text, FIRMWARE)))]));
    let ours = identity("j813ap", "0x8142", "25G72", Some((IMAGE, FIRMWARE)));
    let mut made = build_manifest(&[ours]).into_bytes();
    for edit in data.chunks_exact(3) {
        let at = usize::from(u16::from_le_bytes([edit[0], edit[1]])) % made.len();
        made[at] = edit[2];
    }
    if let Ok(made) = core::str::from_utf8(&made) {
        check(made);
    }
});
