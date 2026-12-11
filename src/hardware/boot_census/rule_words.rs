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

//! The words of the census: each code of rule.rs as the census line prints it.
//! Kept apart from rule.rs, which the extraction includes, because Aeneas
//! does not translate a string literal in a function body.

use super::rule::{Census, Class, Count, Facts, Seen, Why};

pub(crate) fn class_name(c: Class) -> &'static str {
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

pub(crate) fn seen_word(s: Seen) -> &'static str {
    match s {
        Seen::Up => "up",
        Seen::Absent => "absent",
        Seen::Missing => "missing",
        Seen::Held => "held",
    }
}

/// `c` is the count of the row in the device table, whose text `Held` and
/// `Unclaimed` print.
pub(crate) fn why_text(w: Why, c: &Count) -> &'static str {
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

/// The count of a class in the device table; the classes the ACPI tables
/// report have none.
fn count(f: &Facts, class: Class) -> Count {
    match class {
        Class::Keyboard => f.keyboard,
        Class::Pointer => f.pointer,
        Class::Display => f.display,
        Class::Storage => f.storage,
        Class::Network => f.network,
        Class::Usb => f.usb,
        Class::Audio => f.audio,
        _ => Count::default(),
    }
}

/// The reason of each row as the census line prints it, None for a row that is up.
pub(crate) fn reasons(f: &Facts, c: &Census) -> [Option<&'static str>; 11] {
    let mut out = [None; 11];
    for (i, (r, w)) in c.rows.iter().zip(c.why).enumerate() {
        out[i] = w.map(|w| why_text(w, &count(f, r.class)));
    }
    out
}
