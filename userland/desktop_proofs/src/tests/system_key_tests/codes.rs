// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The codes the router hands the shell, and the power key's word.

use crate::router_shell_keys::{
    is_shell_key, KEY_MUTE as ROUTER_MUTE, KEY_POWER as ROUTER_POWER,
    KEY_VOLUME_DOWN as ROUTER_DOWN, KEY_VOLUME_UP as ROUTER_UP,
};
use crate::shell_system_keys::system_key::{
    system_key, SystemKey, POWER_OFF_UNAVAILABLE, SLEEP_NOT_SUPPORTED, SLEEP_SAID_LINE,
};
use crate::shell_system_keys::volume::{volume_key, VolumeKey};
use crate::toast_state::toast::TOAST_TEXT_MAX;
use nonos_app_skeleton::{
    KEY_ESC, KEY_F1, KEY_MUTE, KEY_POWER, KEY_SLEEP, KEY_VOLUME_DOWN, KEY_VOLUME_UP,
};

#[test]
fn the_shell_answers_the_codes_the_router_hands_it() {
    assert_eq!(
        [KEY_MUTE, KEY_VOLUME_DOWN, KEY_VOLUME_UP, KEY_POWER],
        [ROUTER_MUTE, ROUTER_DOWN, ROUTER_UP, ROUTER_POWER]
    );
    // Every key the router sends here past focus is one the shell takes, so
    // none reaches a rename or the Launchpad search as a typed character.
    for code in 0..0x4000u32 {
        assert_eq!(is_shell_key(code), system_key(code).is_some(), "{code:#x}");
    }
    assert_eq!(system_key(KEY_MUTE), Some(SystemKey::Volume(VolumeKey::Mute)));
    assert_eq!(system_key(KEY_VOLUME_DOWN), Some(SystemKey::Volume(VolumeKey::Down)));
    assert_eq!(system_key(KEY_VOLUME_UP), Some(SystemKey::Volume(VolumeKey::Up)));
    assert_eq!(system_key(KEY_POWER), Some(SystemKey::Power));
    assert_eq!(system_key(KEY_SLEEP), Some(SystemKey::Sleep));
    assert_eq!(volume_key(KEY_POWER), None);
    for code in [KEY_ESC, KEY_F1, u32::from(b'm'), u32::from(b'+')] {
        assert_eq!(system_key(code), None, "{code:#x}");
    }
}

#[test]
fn the_power_key_says_the_desktop_cannot_power_off() {
    assert_eq!(POWER_OFF_UNAVAILABLE, b"Power off is not available from the desktop");
    assert!(POWER_OFF_UNAVAILABLE.len() <= TOAST_TEXT_MAX, "cut in a toast");
}

#[test]
fn the_sleep_button_says_nonos_does_not_sleep() {
    assert_eq!(core::str::from_utf8(SLEEP_NOT_SUPPORTED), Ok("NØNOS does not sleep; it stays on"));
    assert!(SLEEP_NOT_SUPPORTED.len() <= TOAST_TEXT_MAX, "cut in a toast");
}

#[test]
fn the_sleep_notice_is_said_on_serial_after_the_screen() {
    assert_eq!(SLEEP_SAID_LINE, b"[SHELL] sleep key: NONOS does not sleep; said on screen\n");
    assert!(SLEEP_SAID_LINE.is_ascii());
    let src = include_str!("../../../../capsule_desktop_shell/src/server/handlers/system_keys.rs");
    let arm = src.find("SystemKey::Sleep => {").expect("sleep arm");
    let toast = src[arm..].find("ctx.toasts.replace(SLEEP_NOT_SUPPORTED,").expect("toast");
    let line = src[arm..].find("debug_line_if_held(SLEEP_SAID_LINE)").expect("line");
    assert!(toast < line);
}

/// What the shell says is drawn as UTF-8, cut at the first byte that is not
/// (`render/ui_font/lines.rs`), so a Latin-1 Ø (`\xD8`) left a toast reading
/// "N". No byte string in the shell's source writes the name so.
#[test]
fn no_line_of_the_shell_writes_the_name_in_latin_1() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_desktop_shell/src");
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(files.len() > 100, "the shell's source is read");
    for f in files {
        let src = std::fs::read_to_string(&f).unwrap();
        assert!(!src.contains("N\\xD8NOS"), "{}: Latin-1 Ø", f.display());
    }
}
