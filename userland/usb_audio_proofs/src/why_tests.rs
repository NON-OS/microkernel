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

//! The lines the driver logs when it lets a device go say what happened
//! in plain words, and the run loop picks the one that fits.

use crate::serve::why::{unplugged, STOPPED, UNPLUGGED, UNPLUGGED_PLAYING};

#[test]
fn an_unplug_during_playback_says_the_sound_is_dropped() {
    assert_eq!(unplugged(false), UNPLUGGED);
    assert_eq!(unplugged(true), UNPLUGGED_PLAYING);
    let playing = core::str::from_utf8(UNPLUGGED_PLAYING).unwrap();
    assert!(playing.contains("unplugged while it played") && playing.contains("dropped"));
    let idle = core::str::from_utf8(UNPLUGGED).unwrap();
    assert!(idle.contains("unplugged") && !idle.contains("played"));
    assert!(core::str::from_utf8(STOPPED).unwrap().contains("stopped answering"));
}

#[test]
fn each_line_fits_the_log() {
    let prefix = b"[usbnet usb-audio] ".len();
    for line in [UNPLUGGED, UNPLUGGED_PLAYING, STOPPED] {
        assert!(prefix + line.len() + 1 <= 160, "a line is cut at 160 bytes");
    }
}

#[test]
fn the_run_loop_says_the_line_for_what_happened() {
    let run = include_str!("../../capsule_driver_usb_audio/src/serve/run.rs");
    assert!(run.contains("give_back(&mut bound, &mut scanner, &mut play, STOPPED);"));
    assert!(run.contains("let why = unplugged_line(play.running);"));
    assert!(run.contains("give_back(&mut bound, &mut scanner, &mut play, why);"));
    assert!(!run.contains("given back\""), "no terse line is left");
}
