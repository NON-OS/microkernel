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

//! The census words (rule_words.rs) and lines (rule_render.rs), mounted
//! beside the rule, against the text rule.rs printed before its names
//! became codes: the old matches are copied here as the oracle.

use super::rule;
use rule::{Class, Count, Seen, Why, CLASSES};

#[path = "../../../src/hardware/boot_census/rule_render.rs"]
mod rule_render;
#[path = "../../../src/hardware/boot_census/rule_words.rs"]
mod rule_words;

pub(super) use rule_render::{render, render_summary};
pub(super) use rule_words::{class_name, reasons, seen_word, why_text};

fn old_name(c: Class) -> &'static str {
    match c {
        Class::Battery => "battery",
        Class::Ac => "ac",
        Class::Lid => "lid",
        Class::Thermal => "thermal",
        Class::Keyboard => "keyboard",
        Class::Pointer => "pointer",
        Class::Display => "display",
        Class::Storage => "storage",
        Class::Network => "network",
        Class::Usb => "usb",
        Class::Audio => "audio",
    }
}

fn old_word(s: Seen) -> &'static str {
    match s {
        Seen::Up => "up",
        Seen::Absent => "absent",
        Seen::Missing => "missing",
        Seen::Held => "held",
    }
}

/// Each reason with the literal rule.rs wrote for it in `census`,
/// `battery`, `from_table` and its constants.
fn old_why(w: Why, c: &Count) -> &'static str {
    match w {
        Why::NoAcpi => "no ACPI tables",
        Why::NotDeclared => "firmware declares none",
        Why::NoCapsule => "the ACPI capsule is not running",
        Why::NoReport => "no report from the ACPI capsule yet",
        Why::ChargeUnread => "present, its charge not read",
        Why::SlotEmpty => "the battery slot is empty",
        Why::AdapterUnread => "adapter state not read",
        Why::LidUnread => "lid state not read",
        Why::ZonesHeld => "zones declared; their temperatures are the ACPI capsule's own",
        Why::NoKeyboard => "no PS/2 or virtual keyboard; USB ones are usb's",
        Why::NoPointer => "no touchpad declared",
        Why::NoDisplay => "no display device",
        Why::NoStorage => "no storage controller",
        Why::NoNetwork => "no network device",
        Why::NoUsb => "no USB host",
        Why::NoAudio => "no audio device",
        Why::Held => c.held_why.unwrap_or("no driver here"),
        Why::Unclaimed => c.unclaimed_by.unwrap_or("not claimed"),
    }
}

const WHYS: [Why; 18] = [
    Why::NoAcpi,
    Why::NotDeclared,
    Why::NoCapsule,
    Why::NoReport,
    Why::ChargeUnread,
    Why::SlotEmpty,
    Why::AdapterUnread,
    Why::LidUnread,
    Why::ZonesHeld,
    Why::NoKeyboard,
    Why::NoPointer,
    Why::NoDisplay,
    Why::NoStorage,
    Why::NoNetwork,
    Why::NoUsb,
    Why::NoAudio,
    Why::Held,
    Why::Unclaimed,
];

#[test]
fn every_class_and_state_prints_as_before() {
    for c in CLASSES {
        assert_eq!(class_name(c), old_name(c), "{c:?}");
    }
    for s in [Seen::Up, Seen::Absent, Seen::Missing, Seen::Held] {
        assert_eq!(seen_word(s), old_word(s), "{s:?}");
    }
}

#[test]
fn every_reason_prints_as_before_with_and_without_the_tables_text() {
    let said =
        Count { held_why: Some("held here"), unclaimed_by: Some("driver_x"), ..Count::default() };
    for c in [Count::default(), said] {
        for w in WHYS {
            assert_eq!(why_text(w, &c), old_why(w, &c), "{w:?}");
        }
    }
}
