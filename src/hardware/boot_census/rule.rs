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

//! The rule of the boot census, pure: what the platform says it has, against
//! what came up, one row a class of device. A row is up, absent (no such
//! hardware, and why), missing (the platform has it and it did not come up,
//! and why) or held (the platform has it and this build does not bring it
//! up by design, and why). The census is green when nothing is missing.
//! The rule holds codes, not text: Aeneas translates no string literal in a
//! function body and no match on a `&'static str`, so the words are
//! those of rule_words.rs, outside the extraction. `hwreport_proofs` mounts both.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Battery,
    Ac,
    Lid,
    Thermal,
    Keyboard,
    Pointer,
    Display,
    Storage,
    Network,
    Usb,
    Audio,
}

pub const CLASSES: [Class; 11] = [
    Class::Battery,
    Class::Ac,
    Class::Lid,
    Class::Thermal,
    Class::Keyboard,
    Class::Pointer,
    Class::Display,
    Class::Storage,
    Class::Network,
    Class::Usb,
    Class::Audio,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Up,
    Absent,
    Missing,
    Held,
}

/// Why a row is not up. `Held` and `Unclaimed` stand for the device
/// the reason of table, the row `Count` text, which the rule never reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NoAcpi,
    NotDeclared,
    NoCapsule,
    NoReport,
    ChargeUnread,
    SlotEmpty,
    AdapterUnread,
    LidUnread,
    ZonesHeld,
    NoKeyboard,
    NoPointer,
    NoDisplay,
    NoStorage,
    NoNetwork,
    NoUsb,
    NoAudio,
    Held,
    Unclaimed,
}

/// A row holds no text: the extraction takes no `&'static str` in a struct
/// its functions read, so the reason of each row rides beside it in `Census`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub class: Class,
    pub expected: u8,
    pub up: u8,
    pub seen: Seen,
}

/// The rows, and beside each the reason it is not up (None when it is).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Census {
    pub rows: [Row; 11],
    pub why: [Option<Why>; 11],
}

/// What the ACPI capsule last said of the battery, from its fresh report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Battery {
    /// No fresh report.
    #[default]
    Unreported,
    /// _STA answered: no battery in the slot.
    Empty,
    /// Present, its charge not read (yet).
    Unread,
    /// Present and reporting its charge.
    Charged,
}

/// The devices of one class in the device table: how many, how many a
/// driver holds, how many no driver here takes by design and why, and the
/// driver that did not claim one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub expected: u8,
    pub up: u8,
    pub held: u8,
    pub held_why: Option<&'static str>,
    pub unclaimed_by: Option<&'static str>,
}

/// What the firmware tables declare: None on a machine without ACPI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Declared {
    pub battery: bool,
    pub ac: bool,
    pub lid: bool,
    pub thermal_zones: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub acpi: Option<Declared>,
    /// The ACPI capsule was spawned and is alive.
    pub acpi_capsule: bool,
    pub battery: Battery,
    /// The report of the capsule carries an adapter state.
    pub ac_known: bool,
    pub lid_known: bool,
    /// The firmware framebuffer the kernel scans out.
    pub boot_framebuffer: bool,
    pub keyboard: Count,
    pub pointer: Count,
    pub display: Count,
    pub storage: Count,
    pub network: Count,
    pub usb: Count,
    pub audio: Count,
}

/// A row and its reason.
type Said = (Row, Option<Why>);

fn row(class: Class, expected: u8, up: u8, seen: Seen, why: Option<Why>) -> Said {
    (Row { class, expected, up, seen }, why)
}

fn up_or(b: bool, seen: Seen, why: Why) -> (Seen, Option<Why>) {
    if b {
        (Seen::Up, None)
    } else {
        (seen, Some(why))
    }
}

/// A row from what the capsule reports, for a device the tables declare.
fn acpi_row(f: &Facts, class: Class, declared: bool, up: (Seen, Option<Why>)) -> Said {
    match f.acpi {
        None => row(class, 0, 0, Seen::Absent, Some(Why::NoAcpi)),
        Some(_) if !declared => row(class, 0, 0, Seen::Absent, Some(Why::NotDeclared)),
        Some(_) if !f.acpi_capsule => row(class, 1, 0, Seen::Missing, Some(Why::NoCapsule)),
        Some(_) => row(class, 1, u8::from(up.0 == Seen::Up), up.0, up.1),
    }
}

/// The state of the battery, apart from whether the tables declare one.
fn charge(b: Battery) -> (Seen, Option<Why>) {
    match b {
        Battery::Charged => (Seen::Up, None),
        Battery::Unreported => (Seen::Missing, Some(Why::NoReport)),
        Battery::Unread => (Seen::Missing, Some(Why::ChargeUnread)),
        Battery::Empty => (Seen::Absent, Some(Why::SlotEmpty)),
    }
}

fn battery(f: &Facts) -> Said {
    acpi_row(f, Class::Battery, f.acpi.unwrap_or_default().battery, charge(f.battery))
}

fn from_table(class: Class, c: &Count, none: Why) -> Said {
    match (c.expected, c.up >= c.expected) {
        (0, _) if c.held > 0 => row(class, 0, 0, Seen::Held, Some(Why::Held)),
        (0, _) => row(class, 0, 0, Seen::Absent, Some(none)),
        (n, true) => row(class, n, c.up, Seen::Up, None),
        (n, false) => row(class, n, c.up, Seen::Missing, Some(Why::Unclaimed)),
    }
}

/// A function of its own, as `display` and `charge` are: inside `census`,
/// Aeneas could not join the branches (Interp.ml, line 609).
fn thermal(acpi: Option<Declared>) -> Said {
    match acpi {
        None => row(Class::Thermal, 0, 0, Seen::Absent, Some(Why::NoAcpi)),
        Some(d) if d.thermal_zones == 0 => {
            row(Class::Thermal, 0, 0, Seen::Absent, Some(Why::NotDeclared))
        }
        Some(d) => {
            row(Class::Thermal, d.thermal_zones.min(255) as u8, 0, Seen::Held, Some(Why::ZonesHeld))
        }
    }
}

/// The firmware framebuffer is a display that came up, whatever the
/// device table says.
fn display(boot_framebuffer: bool, table: Said) -> Said {
    if boot_framebuffer && table.0.seen != Seen::Up {
        let (e, u) = (table.0.expected.max(1), table.0.up.max(1));
        row(Class::Display, e, u, Seen::Up, None)
    } else {
        table
    }
}

pub fn census(f: &Facts) -> Census {
    let d = f.acpi.unwrap_or_default();
    let said = [
        battery(f),
        acpi_row(f, Class::Ac, d.ac, up_or(f.ac_known, Seen::Missing, Why::AdapterUnread)),
        acpi_row(f, Class::Lid, d.lid, up_or(f.lid_known, Seen::Missing, Why::LidUnread)),
        thermal(f.acpi),
        from_table(Class::Keyboard, &f.keyboard, Why::NoKeyboard),
        from_table(Class::Pointer, &f.pointer, Why::NoPointer),
        display(f.boot_framebuffer, from_table(Class::Display, &f.display, Why::NoDisplay)),
        from_table(Class::Storage, &f.storage, Why::NoStorage),
        from_table(Class::Network, &f.network, Why::NoNetwork),
        from_table(Class::Usb, &f.usb, Why::NoUsb),
        from_table(Class::Audio, &f.audio, Why::NoAudio),
    ];
    Census { rows: said.map(|s| s.0), why: said.map(|s| s.1) }
}

#[path = "rule_tally.rs"]
mod tally;
pub use tally::Tally;
