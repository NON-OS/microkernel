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

//! What the boot says the power button will do, one line for each case
//! `init` meets: no FADT, the firmware left in charge, polled, or reported
//! through AML or a register NONOS does not read. Each says plainly what is
//! missing and what the person can do instead. Kept apart from
//! `hw::power_button`, whose extraction takes no string, so the proofs read
//! the very words a boot says.

use crate::arch::x86_64::acpi::hw::power_button::Button;

pub(super) const NO_FADT: &[u8] = b"[ACPI] power button: the firmware's power table (FADT) is \
    missing, so the button stays with the firmware";
pub(super) const ACPI_OFF: &[u8] = b"[ACPI] power button: the firmware kept its power features to \
    itself (ACPI mode off), so the button stays with the firmware";
pub(super) const POLLED: &[u8] =
    b"[ACPI] power button: read by NONOS; a press goes to the desktop as the Power key";
pub(super) const POLLED_OFF: &[u8] =
    b"[ACPI] power button: read by NONOS; a press powers off, as this image has no desktop";
pub(super) const AML: &[u8] = b"[ACPI] power button: the firmware reports it through code NONOS \
    cannot run; use Power Off in the desktop's menu, or hold the button to force power off";
pub(super) const REDUCED: &[u8] = b"[ACPI] power button: on this kind of machine the firmware \
    reports it through code NONOS cannot run; use Power Off in the desktop's menu";
pub(super) const NOT_PORT: &[u8] = b"[ACPI] power button: the firmware puts it where NONOS cannot \
    read it; use Power Off in the desktop's menu";

/// The line for a button the FADT classified; a fixed one in ACPI mode is
/// polled, and `ACPI_OFF` replaces it when the firmware kept ACPI mode off.
pub(super) fn said(button: &Button) -> &'static [u8] {
    match button {
        Button::Fixed { .. } => POLLED,
        Button::ControlMethod => AML,
        Button::HwReduced => REDUCED,
        Button::Unreachable => NOT_PORT,
    }
}
