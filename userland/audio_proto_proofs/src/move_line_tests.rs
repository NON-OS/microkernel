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

//! A move between outputs is logged in plain words: back on a fixed sink,
//! the USB device is gone; on the USB driver, a device came ready. The
//! start line the boot matrix reads is kept.

use crate::sink_choose::{BACK_LINES, SINKS, SINK_LINES, USB_LINE};

#[test]
fn each_line_back_names_its_own_sink() {
    for (i, name) in SINKS.iter().enumerate() {
        let back = BACK_LINES[i];
        assert!(back.starts_with("[AUDIO] the USB audio device is gone;"), "{back}");
        assert!(back.ends_with(&format!("sound plays through {name}\n")), "{back}");
        assert!(SINK_LINES[i].ends_with(&format!("output {name}\n")));
    }
    assert!(USB_LINE.starts_with("[AUDIO] a USB audio device is ready;"));
    assert!(USB_LINE.ends_with("through driver.usb_audio0\n"));
}

#[test]
fn the_start_says_the_output_and_a_move_says_why() {
    assert_eq!(SINK_LINES[0], "[AUDIO] output driver.hda0\n", "the boot matrix reads it");
    let switch = include_str!("../../capsule_audio/src/sink/switch.rs");
    assert!(switch.contains("mark(self.move_line());"));
    assert!(!switch.contains("output_line"), "a move no longer logs the start line");
    let client = include_str!("../../capsule_audio/src/sink/client.rs");
    let at = client.find("pub fn move_line(&self)").expect("move_line");
    let body = &client[at..at + 220];
    assert!(body.contains("Some((port, i)) if port == self.port.get() => BACK_LINES[i],"));
    assert!(body.contains("_ => USB_LINE,"));
}
