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

//! What the ACPI service's first lines mean, in words a person reads, said
//! after each: the counted lines stay as the tools read them. Pure: the
//! host proofs mount this file as it is.

pub(crate) const NO_FADT: &[u8] = b"No power table (FADT) from the firmware: the ACPI service has \
    nothing to run, and the power button, lid and battery stay with the firmware";
pub(crate) const NO_DSDT: &[u8] =
    b"No device table (DSDT) from the firmware: the ACPI service has \
    nothing to run, and the battery, lid and buttons stay unknown";
pub(crate) const MODE_ENTERED: &[u8] =
    b"The firmware handed its power events to N\xC3\x98NOS when asked (ACPI mode)";
pub(crate) const MODE_ALREADY: &[u8] =
    b"The firmware had already handed its power events to N\xC3\x98NOS (ACPI mode)";
pub(crate) const MODE_NOT_ENTERED: &[u8] = b"The firmware kept its power events (ACPI mode not \
    entered): the power button, lid and battery events may not reach N\xC3\x98NOS";
pub(crate) const FADT_UNREADABLE: &[u8] = b"The power table (FADT) does not read: the power \
    button, lid and battery events are not served";
pub(crate) const PORTS_REFUSED: &[u8] = b"The ports the power events come through were refused \
    to the ACPI service: the power button, lid and battery events are not served";
pub(crate) const NO_EVENTS: &[u8] = b"The firmware's event interrupt (SCI) could not be taken: \
    the power button, lid and battery events are not served";
/// A DSDT the interpreter refused, or stopped while it loaded: no AML is
/// served (`load_rule`).
pub(crate) const DSDT_REFUSED: &[u8] = b"The firmware's device table (DSDT) does not read: \
    the ACPI service runs none of its code, and the battery, lid and buttons stay unknown";
pub(crate) const DSDT_CUT: &[u8] = b"The firmware's device table (DSDT) ran without end while \
    loading and was stopped: the ACPI service runs none of its code, and the battery, lid \
    and buttons stay unknown";
/// Said around the SSDT's number: one left out, the rest loaded.
pub(crate) const SSDT_REFUSED: (&[u8], &[u8]) = (
    b"One of the firmware's extra device tables (SSDT ",
    b") does not read and is left out; the others are loaded",
);
pub(crate) const SSDT_CUT: (&[u8], &[u8]) = (
    b"One of the firmware's extra device tables (SSDT ",
    b") ran without end while loading and was stopped; the others are loaded",
);
pub(crate) const NO_EC: &[u8] = b"No embedded controller: the firmware lists none";
pub(crate) const EC_FOUND: &[u8] = b"Embedded controller found: the ACPI service answers its \
    queries; battery, lid and hotkey events often come through it";

/// Said around a count: the head, the count, then the tail.
pub(crate) const LOADED: (&[u8], &[u8]) =
    (b"The firmware's device code (AML) is loaded: ", b" objects");
pub(crate) const LISTED: (&[u8], &[u8], &[u8]) =
    (b"", b" devices found in the firmware's device list; ", b" entries could not be read");
pub(crate) const OSC_OK: &[u8] =
    b"The firmware handed N\xC3\x98NOS control of its platform features (_OSC)";
pub(crate) const OSC_REFUSED: &[u8] =
    b"The firmware kept control of its platform features (_OSC refused)";
pub(crate) const BRIDGE_OK: &[u8] =
    b"PCI host bridge: the firmware agreed with N\xC3\x98NOS on its PCI features (_OSC)";
pub(crate) const BRIDGE_REFUSED: &[u8] =
    b"PCI host bridge: the firmware kept control of its PCI features (_OSC refused)";
pub(crate) const HOTKEYS: [&[u8]; 4] = [
    b"Laptop hotkeys: ",
    b" firmware event sources (WMI), ",
    b" Intel hotkey devices and ",
    b" Intel button devices found",
];

/// Said at the end of a hotkey event's line: the code stays as it came, for
/// whoever maps that laptop's keys.
pub(crate) const KEY_UNLISTED: &[u8] =
    b": a hotkey sent a code the firmware does not list, and nothing is done with it";
pub(crate) const KEY_EVENT: &[u8] =
    b" (a hotkey the firmware reports; nothing is done with it yet)";
pub(crate) const KEY_HID: &[u8] =
    b" (a key from the Intel hotkey device; nothing is done with it yet)";
pub(crate) const KEY_BUTTON: &[u8] =
    b" (a press from the Intel button device; nothing is done with it yet)";
pub(crate) const EVENT_LISTED: &[u8] = b" (a hotkey event the firmware can send)";
