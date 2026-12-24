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

//! What this release leaves off, in plain words (release/off_words.rs):
//! each says which part is off in this release and what that leaves, and
//! none leans on a method, a Notify value or an op's name.

#[path = "../../capsule_acpi/src/release/off_words.rs"]
mod off_words;

use off_words::*;

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

#[test]
fn each_line_says_the_part_is_off_in_this_release() {
    let hotplug = [HOTPLUG_AT_START, HOTPLUG_ASKED[0]];
    let wake = [WAKE_AT_START, WAKE_ASKED[0], WAKE_REFUSED];
    for l in hotplug {
        assert!(text(l).starts_with("Hot plug is off in this release: "), "{}", text(l));
    }
    for l in wake {
        assert!(text(l).starts_with("Runtime wake is off in this release: "), "{}", text(l));
    }
}

#[test]
fn a_device_asking_is_named_and_what_follows_is_said() {
    let hp = [HOTPLUG_ASKED[0], b"\\_SB_.PCI0.RP01", HOTPLUG_ASKED[1]].concat();
    assert_eq!(
        text(&hp),
        "Hot plug is off in this release: the firmware said a device under \\_SB_.PCI0.RP01 \
         came, went or is to be taken out, and it is left as it was until the next start"
    );
    let w = [WAKE_ASKED[0], b"\\_SB_.PCI0.XHC_", WAKE_ASKED[1]].concat();
    assert_eq!(
        text(&w),
        "Runtime wake is off in this release: \\_SB_.PCI0.XHC_ asked to be woken, and nothing \
         is done"
    );
    assert!(text(WAKE_REFUSED).ends_with("and was refused"));
}

#[test]
fn no_line_leans_on_a_method_value_or_op() {
    let all = [HOTPLUG_AT_START, WAKE_AT_START, WAKE_REFUSED]
        .into_iter()
        .chain(HOTPLUG_ASKED)
        .chain(WAKE_ASKED);
    for l in all {
        for word in ["_STA", "_EJ", "_PRW", "Notify", "0x", "DEVICE_POWER", "EPERM", "hotplug"] {
            assert!(!text(l).contains(word), "{}: {word}", text(l));
        }
    }
}
