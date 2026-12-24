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

//! The ACPI service's first lines in plain words (boot/plain_words.rs):
//! each says what is missing or found and what a person loses by it, and
//! leans on a table's short name only beside what the table is.

#[path = "../../capsule_acpi/src/boot/plain_words.rs"]
mod plain_words;

use plain_words::*;

const ALL: [&[u8]; 12] = [
    NO_FADT,
    NO_DSDT,
    MODE_ENTERED,
    MODE_ALREADY,
    MODE_NOT_ENTERED,
    FADT_UNREADABLE,
    PORTS_REFUSED,
    NO_EVENTS,
    NO_EC,
    EC_FOUND,
    DSDT_REFUSED,
    DSDT_CUT,
];

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

#[test]
fn each_line_is_its_own_and_starts_with_a_capital() {
    for (i, a) in ALL.iter().enumerate() {
        assert!(text(a).starts_with(|c: char| c.is_ascii_uppercase()), "{}", text(a));
        assert!(ALL[i + 1..].iter().all(|b| b != a), "{}", text(a));
    }
}

#[test]
fn a_table_or_mode_is_named_beside_what_it_is() {
    for (line, short, plain) in [
        (NO_FADT, "(FADT)", "power table"),
        (NO_DSDT, "(DSDT)", "device table"),
        (DSDT_REFUSED, "(DSDT)", "device table"),
        (DSDT_CUT, "(DSDT)", "device table"),
        (FADT_UNREADABLE, "(FADT)", "power table"),
        (NO_EVENTS, "(SCI)", "event interrupt"),
        (MODE_NOT_ENTERED, "ACPI mode", "power events"),
    ] {
        let t = text(line);
        assert!(t.contains(short) && t.contains(plain), "{t}");
    }
}

#[test]
fn what_is_lost_is_said_where_something_is_lost() {
    for line in [NO_FADT, FADT_UNREADABLE, PORTS_REFUSED, NO_EVENTS] {
        assert!(text(line).contains("power button, lid and battery"), "{}", text(line));
    }
    for line in [NO_DSDT, DSDT_REFUSED, DSDT_CUT] {
        assert!(text(line).contains("battery, lid and buttons stay unknown"), "{}", text(line));
    }
}

#[test]
fn no_line_leans_on_a_register_or_object_name() {
    for line in ALL {
        for word in ["GPE", "_PRW", "_L", "SLP_", "PM1", "errno"] {
            assert!(!text(line).contains(word), "{}: {word}", text(line));
        }
    }
}

#[test]
fn the_counted_lines_read_as_sentences_and_name_aml_wmi_and_osc_beside_what_they_are() {
    assert!(text(LOADED.0).contains("device code (AML) is loaded"));
    assert!(text(LISTED.1).contains("devices found in the firmware's device list"));
    assert!(text(OSC_OK).contains("handed NØNOS control") && text(OSC_OK).contains("(_OSC)"));
    assert!(
        text(OSC_REFUSED).contains("kept control") && text(OSC_REFUSED).contains("_OSC refused")
    );
    assert!(
        text(BRIDGE_OK).starts_with("PCI host bridge: ")
            && text(BRIDGE_REFUSED).starts_with("PCI host bridge: ")
    );
    assert!(text(HOTKEYS[0]).starts_with("Laptop hotkeys") && text(HOTKEYS[1]).contains("(WMI)"));
    for w in HOTKEYS {
        assert!(!text(w).contains('=') && !text(w).contains("intel_"), "{}", text(w));
    }
}

#[test]
fn a_hotkey_event_says_it_is_a_hotkey_and_that_nothing_is_done_with_it() {
    for w in [KEY_UNLISTED, KEY_EVENT, KEY_HID, KEY_BUTTON] {
        let t = text(w);
        assert!(t.contains("nothing is done with it"), "{t}");
        assert!(!t.contains('=') && !t.contains("0x") && !t.contains("WMI"), "{t}");
    }
    assert!(text(KEY_UNLISTED).starts_with(": a hotkey"));
    for w in [KEY_EVENT, KEY_HID, KEY_BUTTON, EVENT_LISTED] {
        assert!(text(w).starts_with(" (") && text(w).ends_with(')'), "{}", text(w));
    }
    assert!(text(KEY_HID).contains("Intel hotkey device"));
    assert!(text(KEY_BUTTON).contains("Intel button device"));
}

/// A table refused, or stopped while it loaded, says which table and what
/// follows: a DSDT that none of the firmware's code runs; an SSDT, by its
/// number, that it alone is left out.
#[test]
fn a_refused_table_says_which_and_what_follows() {
    assert!(text(DSDT_REFUSED).contains("does not read"));
    assert!(text(DSDT_CUT).contains("ran without end while loading and was stopped"));
    for (head, tail) in [SSDT_REFUSED, SSDT_CUT] {
        assert!(text(head).starts_with("One of the firmware's extra device tables (SSDT "));
        assert!(text(tail).starts_with(") ") && text(tail).ends_with("the others are loaded"));
    }
    assert!(text(SSDT_CUT.1).contains("ran without end while loading and was stopped"));
    assert!(text(SSDT_REFUSED.1).contains("does not read and is left out"));
}
