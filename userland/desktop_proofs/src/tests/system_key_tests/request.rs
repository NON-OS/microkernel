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

//! The request a press sends, and the notice it puts up.

use super::rig::{said, v};
use crate::shell_system_keys::volume::keys::after_key;
use crate::shell_system_keys::volume::{press, said_line, Heard, VolumeKey, SAID_LINE_MAX};
use nonos_audio_proto::{
    read_volume_request, HDR_LEN, OP_SET_VOLUME, OUTPUT_NEEDS_SOF, OUTPUT_NO_DEVICE, VOLUME_MSG_LEN,
};

#[test]
fn a_press_sends_the_volume_it_asks_for() {
    for (now, key) in [
        (v(40, false), VolumeKey::Up),
        (v(40, false), VolumeKey::Down),
        (v(40, false), VolumeKey::Mute),
        (v(100, false), VolumeKey::Up),
        (v(0, true), VolumeKey::Down),
    ] {
        let mut out = [0u8; VOLUME_MSG_LEN];
        let (want, n) = press(now, key, 2, &mut out);
        assert_eq!(want, after_key(now, key));
        assert_eq!(n, VOLUME_MSG_LEN);
        assert_eq!(u16::from_le_bytes([out[6], out[7]]), OP_SET_VOLUME);
        assert_eq!(u32::from_le_bytes([out[12], out[13], out[14], out[15]]), 2);
        assert_eq!(read_volume_request(&out[HDR_LEN..n]), Some(want), "{now:?} {key:?}");
    }
    let (_, n) = press(v(40, false), VolumeKey::Up, 2, &mut [0u8; VOLUME_MSG_LEN - 1]);
    assert_eq!(n, 0, "a buffer too short sends nothing");
}

#[test]
fn the_notice_says_the_level_or_muted_or_that_nothing_plays() {
    assert_eq!(said(Heard::Playing(v(45, false))), "Volume 45%");
    assert_eq!(said(Heard::Playing(v(100, false))), "Volume 100%");
    assert_eq!(said(Heard::Playing(v(5, false))), "Volume 5%");
    assert_eq!(said(Heard::Playing(v(0, false))), "Volume 0%");
    assert_eq!(said(Heard::Playing(v(45, true))), "Muted");
    assert_eq!(said(Heard::NoOutput(None)), "No sound output");
    assert_eq!(
        said(Heard::NoOutput(Some(OUTPUT_NEEDS_SOF))),
        "No sound output: Needs Intel SOF firmware"
    );
    assert_eq!(said(Heard::NoOutput(Some(OUTPUT_NO_DEVICE))), "No sound output: No sound device");
}

#[test]
fn the_console_is_told_what_the_key_showed() {
    let mut out = [0u8; SAID_LINE_MAX];
    let n = said_line(b"Volume 45%", &mut out);
    assert_eq!(&out[..n], b"[SHELL] volume key: Volume 45%; said on screen\n");
    let n = said_line(b"No sound output: No sound device", &mut out);
    assert_eq!(
        &out[..n],
        b"[SHELL] volume key: No sound output: No sound device; said on screen\n"
    );
}

#[test]
fn every_notice_fits_the_console_line_whole() {
    use crate::shell_system_keys::volume::notice;
    for code in 0..9 {
        let mut toast = [0u8; 128];
        let n = notice(Heard::NoOutput(Some(code)), &mut toast);
        let mut out = [0u8; SAID_LINE_MAX];
        let m = said_line(&toast[..n], &mut out);
        assert!(out[..m].ends_with(b"; said on screen\n"), "code {code}");
    }
}

#[test]
fn the_shell_says_the_line_beside_the_toast() {
    let keys = include_str!("../../../../capsule_desktop_shell/src/server/handlers/system_keys.rs");
    assert!(keys.contains("let m = said_line(&line[..n], &mut said);"));
    assert!(keys.contains("debug_line_if_held(&said[..m]);"));
}
