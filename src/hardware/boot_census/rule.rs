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
//! `kernel_proofs` and `hwreport_proofs` mount this file.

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

impl Class {
    pub fn name(self) -> &'static str {
        match self {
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Up,
    Absent,
    Missing,
    Held,
}

impl Seen {
    pub fn word(self) -> &'static str {
        match self {
            Seen::Up => "up",
            Seen::Absent => "absent",
            Seen::Missing => "missing",
            Seen::Held => "held",
        }
    }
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
    pub why: [Option<&'static str>; 11],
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

const NO_ACPI: &str = "no ACPI tables";
const NOT_DECLARED: &str = "firmware declares none";
const NO_CAPSULE: &str = "the ACPI capsule is not running";
const NO_REPORT: &str = "no report from the ACPI capsule yet";

/// A row and its reason.
type Said = (Row, Option<&'static str>);

fn row(class: Class, expected: u8, up: u8, seen: Seen, why: Option<&'static str>) -> Said {
    (Row { class, expected, up, seen }, why)
}

fn up_or(b: bool, seen: Seen, why: &'static str) -> (Seen, Option<&'static str>) {
    if b {
        (Seen::Up, None)
    } else {
        (seen, Some(why))
    }
}

/// A row from what the capsule reports, for a device the tables declare.
fn acpi_row(f: &Facts, class: Class, declared: bool, up: (Seen, Option<&'static str>)) -> Said {
    match f.acpi {
        None => row(class, 0, 0, Seen::Absent, Some(NO_ACPI)),
        Some(_) if !declared => row(class, 0, 0, Seen::Absent, Some(NOT_DECLARED)),
        Some(_) if !f.acpi_capsule => row(class, 1, 0, Seen::Missing, Some(NO_CAPSULE)),
        Some(_) => row(class, 1, u8::from(up.0 == Seen::Up), up.0, up.1),
    }
}

fn battery(f: &Facts) -> Said {
    let seen = match f.battery {
        Battery::Charged => (Seen::Up, None),
        Battery::Unreported => (Seen::Missing, Some(NO_REPORT)),
        Battery::Unread => (Seen::Missing, Some("present, its charge not read")),
        Battery::Empty => (Seen::Absent, Some("the battery slot is empty")),
    };
    acpi_row(f, Class::Battery, f.acpi.unwrap_or_default().battery, seen)
}

fn from_table(class: Class, c: &Count, none: &'static str) -> Said {
    match (c.expected, c.up >= c.expected) {
        (0, _) if c.held > 0 => {
            row(class, 0, 0, Seen::Held, Some(c.held_why.unwrap_or("no driver here")))
        }
        (0, _) => row(class, 0, 0, Seen::Absent, Some(none)),
        (n, true) => row(class, n, c.up, Seen::Up, None),
        (n, false) => {
            row(class, n, c.up, Seen::Missing, Some(c.unclaimed_by.unwrap_or("not claimed")))
        }
    }
}

pub fn census(f: &Facts) -> Census {
    let d = f.acpi.unwrap_or_default();
    let thermal = match f.acpi {
        None => row(Class::Thermal, 0, 0, Seen::Absent, Some(NO_ACPI)),
        Some(d) if d.thermal_zones == 0 => {
            row(Class::Thermal, 0, 0, Seen::Absent, Some(NOT_DECLARED))
        }
        Some(d) => row(
            Class::Thermal,
            d.thermal_zones.min(255) as u8,
            0,
            Seen::Held,
            Some("zones declared; their temperatures are the ACPI capsule's own"),
        ),
    };
    let mut display = from_table(Class::Display, &f.display, "no display device");
    if f.boot_framebuffer && display.0.seen != Seen::Up {
        let (e, u) = (display.0.expected.max(1), display.0.up.max(1));
        display = row(Class::Display, e, u, Seen::Up, None);
    }
    let said = [
        battery(f),
        acpi_row(f, Class::Ac, d.ac, up_or(f.ac_known, Seen::Missing, "adapter state not read")),
        acpi_row(f, Class::Lid, d.lid, up_or(f.lid_known, Seen::Missing, "lid state not read")),
        thermal,
        from_table(Class::Keyboard, &f.keyboard, "no PS/2 or virtual keyboard; USB ones are usb's"),
        from_table(Class::Pointer, &f.pointer, "no touchpad declared"),
        display,
        from_table(Class::Storage, &f.storage, "no storage controller"),
        from_table(Class::Network, &f.network, "no network device"),
        from_table(Class::Usb, &f.usb, "no USB host"),
        from_table(Class::Audio, &f.audio, "no audio device"),
    ];
    Census { rows: said.map(|s| s.0), why: said.map(|s| s.1) }
}

#[path = "rule_render.rs"]
mod render;
pub use render::{render, render_summary};
#[path = "rule_tally.rs"]
mod tally;
pub use tally::Tally;
