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

//! An audio device with no stream either USB audio driver can use is
//! named on the log in plain words, and only such a device.

use crate::devices::*;
use crate::uac::{playback, unplayable, UNPLAYABLE};

/// A speaker whose one alternate plays `rates` in 16-bit stereo.
fn speaker(rates: &[u32]) -> Vec<u8> {
    let (ac, off, on) = (iface(0, 0, 1, 0), iface(1, 0, 2, 0), iface(1, 1, 2, 0));
    let (gen, fmt) = (as_general(1), format_i(2, 16, rates, (0, 0)));
    let (ep, cs) = (iso_ep(0x01, 0x0d, 192, 1), cs_ep(0x00));
    config(&[&ac, &output_terminal(0x0301), &off, &on, &gen, &fmt, &ep, &cs])
}

#[test]
fn a_device_either_driver_streams_is_not_named() {
    assert!(!unplayable(&[qemu_usb_audio()]));
    assert!(!unplayable(&[headset()]));
    let mic = config(&[
        &iface(0, 0, 1, 0),
        &iface(1, 1, 2, 0),
        &as_general(1),
        &format_i(1, 16, &[48_000], (0, 0)),
        &iso_ep(0x81, 0x05, 96, 1),
        &cs_ep(0x01),
    ]);
    assert!(playback(&mic).is_none());
    assert!(!unplayable(&[mic]), "a microphone is driver.usb_mic0's");
}

#[test]
fn a_speaker_at_44_1_khz_only_is_named() {
    let c = speaker(&[44_100]);
    assert!(playback(&c).is_none());
    assert!(unplayable(&[c]));
    assert!(!unplayable(&[speaker(&[48_000])]));
}

#[test]
fn descriptors_cut_or_lying_about_a_length_are_named() {
    let good = qemu_usb_audio();
    let at = good.len() - 16;
    assert!(unplayable(&[good[..at].to_vec()]), "cut inside the endpoint");
    let mut lying = good.clone();
    let fmt = 9 + 9 + 9 + 9 + 9 + 7;
    lying[fmt] = 0xff;
    assert!(unplayable(&[lying]), "a format descriptor longer than the rest");
}

#[test]
fn a_device_with_no_audio_interface_is_not_named() {
    let hid = config(&[&[9, 0x04, 0, 0, 1, 0x03, 1, 1, 0]]);
    assert!(!unplayable(std::slice::from_ref(&hid)));
    assert!(!unplayable::<Vec<u8>>(&[]));
    assert!(!unplayable(&[hid, speaker(&[48_000])]));
}

#[test]
fn one_configuration_that_plays_keeps_the_device_unnamed() {
    assert!(!unplayable(&[speaker(&[44_100]), speaker(&[48_000])]));
    assert!(unplayable(&[speaker(&[44_100]), speaker(&[96_000])]));
}

#[test]
fn the_line_fits_the_log_and_bind_says_it_only_then() {
    let prefix = b"[usbnet usb-audio] port 255 ffff:ffff: ".len();
    assert!(prefix + UNPLAYABLE.len() < 160, "a line is cut at 160 bytes");
    let bind = include_str!("../../capsule_driver_usb_audio/src/bind.rs");
    let at = bind.find("if unplayable(&found.configs) {").expect("bind asks");
    let said = bind.find("UNPLAYABLE, None);").expect("bind says it");
    let refused = bind.find("return Bind::NotOurs;").expect("and refuses");
    assert!(at < said && said < refused);
}
