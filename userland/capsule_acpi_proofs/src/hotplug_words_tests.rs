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

//! A battery put in or taken out and a dock docked or let go, in plain
//! words (power/presence_words.rs, hotplug/dock_words.rs), and a check of
//! devices that ran out of time (hotplug/check_words.rs): each says what
//! happened and what follows, and nothing is said when nothing changed.

#[path = "../../capsule_acpi/src/hotplug/check_words.rs"]
mod check_words;
#[path = "../../capsule_acpi/src/hotplug/dock_words.rs"]
mod dock_words;
#[path = "../../capsule_acpi/src/power/presence_words.rs"]
mod presence_words;

use check_words::{seconds, CUT, CUT_END};
use dock_words::{DOCKED, NOT_DOCKED, UNDOCKED};
use presence_words::{presence_words, PUT_IN, TAKEN_OUT};

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

#[test]
fn a_battery_put_in_or_taken_out_is_said_and_nothing_else_is() {
    assert_eq!(presence_words(false, true), Some(PUT_IN));
    assert_eq!(presence_words(true, false), Some(TAKEN_OUT));
    assert_eq!(presence_words(true, true), None);
    assert_eq!(presence_words(false, false), None);
    assert!(text(PUT_IN).starts_with("A battery was put in") && text(PUT_IN).contains("read now"));
    let out = text(TAKEN_OUT);
    assert!(
        out.starts_with("A battery was taken out") && out.contains("no longer counted or shown")
    );
}

#[test]
fn a_dock_says_what_became_of_its_devices() {
    assert!(
        text(DOCKED).starts_with("The laptop was docked") && text(DOCKED).contains("looked for")
    );
    assert!(text(NOT_DOCKED).contains("did not answer") && text(NOT_DOCKED).contains("not used"));
    assert!(
        text(UNDOCKED).starts_with("The laptop was undocked") && text(UNDOCKED).contains("let go")
    );
}

#[test]
fn no_line_leans_on_a_method_or_notify_value() {
    for line in [PUT_IN, TAKEN_OUT, DOCKED, NOT_DOCKED, UNDOCKED, CUT_END].into_iter().chain(CUT) {
        for word in ["_STA", "_DCK", "_EJ", "_BST", "0x8", "Notify", "hotplug"] {
            assert!(!text(line).contains(word), "{}: {word}", text(line));
        }
    }
}

/// The plain line `look.rs` builds for a check cut at `looked` of `of`.
fn cut_line(at: &str, ms: u64, looked: usize, of: usize) -> String {
    let piece = |i: usize| text(CUT[i]);
    format!(
        "{}{at}{}{}{}{looked}{}{of}{}",
        piece(0),
        piece(1),
        seconds(ms),
        piece(2),
        piece(3),
        text(CUT_END)
    )
}

#[test]
fn a_check_out_of_time_says_how_far_it_got_and_what_is_left() {
    let line = cut_line("\\_SB_.PCI0.RP01", 2003, 19, 256);
    assert_eq!(
        line,
        "Looking again at the devices under \\_SB_.PCI0.RP01 stopped after 3 seconds with 19 \
         of 256 looked at: the firmware was too slow to answer for them all, and the others \
         are left as they were until it asks again"
    );
}

#[test]
fn the_seconds_said_are_never_fewer_than_spent() {
    assert_eq!([0, 1, 999, 1000, 1001, 2000, 2001].map(seconds), [0, 1, 1, 1, 2, 2, 3]);
}
