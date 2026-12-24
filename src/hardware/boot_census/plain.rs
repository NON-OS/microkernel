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

//! The census rows of the devices the ACPI tables report, said in words a
//! person reads: "No battery: the firmware lists none". Each follows its
//! `[CENSUS]` line on serial as a `[DEVICES]` line; the `[CENSUS]` lines stay
//! as the tools read them. Pure: the host proofs mount this file as it is.

use super::rule::{Class, Row, Seen, Why};

/// The sentence for the row of a battery, power adapter, lid or thermal
/// zones, from the row and the reason it is not up; None for the other
/// classes, whose own lines say what they are.
pub(crate) fn plain(r: &Row, why: Option<Why>) -> Option<&'static str> {
    let up = r.seen == Seen::Up;
    Some(match r.class {
        Class::Battery => battery(up, why),
        Class::Ac => adapter(up, why),
        Class::Lid => lid(up, why),
        Class::Thermal => thermal(up, why),
        _ => return None,
    })
}

fn battery(up: bool, why: Option<Why>) -> &'static str {
    match why {
        _ if up => "Battery: present, its charge read",
        Some(Why::NoAcpi) => "Battery not known: the machine gives no ACPI tables",
        Some(Why::NotDeclared) => "No battery: the firmware lists none",
        Some(Why::NoCapsule) => "Battery not read: the ACPI service is not running",
        Some(Why::NoReport) => "Battery not read yet: the ACPI service has not reported",
        Some(Why::ChargeUnread) => "Battery present, but its charge could not be read",
        Some(Why::SlotEmpty) => "No battery in the slot",
        _ => "Battery not read",
    }
}

fn adapter(up: bool, why: Option<Why>) -> &'static str {
    match why {
        _ if up => "Power adapter: present, its state read",
        Some(Why::NoAcpi) => "Power adapter not known: the machine gives no ACPI tables",
        Some(Why::NotDeclared) => "No power adapter: the firmware lists none",
        Some(Why::NoCapsule) => "Power adapter not read: the ACPI service is not running",
        Some(Why::AdapterUnread) => {
            "Power adapter present, but whether it is plugged in could not be read"
        }
        _ => "Power adapter not read",
    }
}

fn lid(up: bool, why: Option<Why>) -> &'static str {
    match why {
        _ if up => "Lid: present, its state read",
        Some(Why::NoAcpi) => "Lid not known: the machine gives no ACPI tables",
        Some(Why::NotDeclared) => "No lid: the firmware lists none",
        Some(Why::NoCapsule) => "Lid not read: the ACPI service is not running",
        Some(Why::LidUnread) => "Lid present, but whether it is open could not be read",
        _ => "Lid not read",
    }
}

fn thermal(up: bool, why: Option<Why>) -> &'static str {
    match why {
        _ if up => "Thermal zones: read",
        Some(Why::NoAcpi) => "Thermal zones not known: the machine gives no ACPI tables",
        Some(Why::NotDeclared) => "No thermal zones: the firmware lists none",
        Some(Why::ZonesHeld) => "Thermal zones listed; the ACPI service reads their temperatures",
        _ => "Thermal zones not read",
    }
}

/// The thermal row's second sentence, from the last thermal word the ACPI
/// service sent: whether a zone is over its critical or its hot
/// temperature. None with no word under three minutes old, or one with
/// neither: the row's own sentence then says all there is.
pub(crate) fn thermal_now(word: Option<(bool, bool)>) -> Option<&'static str> {
    match word? {
        (_, true) => Some("A thermal zone is over its critical temperature"),
        (true, false) => Some("A thermal zone is over its hot temperature, below its critical one"),
        (false, false) => None,
    }
}

/// Said after the thermal row on a machine with ACPI tables whose DSDT the
/// kernel could not read: the four rows above it then say only that the
/// firmware lists nothing, not that the machine has none.
pub(crate) fn no_device_table(acpi_tables: bool, dsdt_read: bool) -> Option<&'static str> {
    (acpi_tables && !dsdt_read).then_some(
        "The firmware gives no device table (DSDT) NONOS can read: whether this machine has a \
         battery, a power adapter, a lid or thermal zones is not known",
    )
}

/// The census summary in a sentence, said after its `[CENSUS] summary` line:
/// whether every device it expected came up. Where some did not, their count
/// is said before `NOT_UP`.
pub(crate) const ALL_UP: &str = "Every device the census expected came up";
pub(crate) const NOT_UP: &str =
    " of the devices the census expected did not come up; the lines above say which";
