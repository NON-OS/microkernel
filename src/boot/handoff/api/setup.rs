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

//! The kernel setup choices of this boot, read once from the module the
//! loader left and never changed after. docs/boot/kernel-setup.md lists what
//! acts on each.

use super::super::types::setup::{Choices, DEFAULTS, MODULE_KIND_SETUP, SETUP_LEN};
use super::setup_rule::{taken, Found};
use super::{boot_profile, BootProfile};
use crate::security::boot::modules::module_bytes;
use crate::sys::serial::Line;

static CHOICES: spin::Once<Choices> = spin::Once::new();

/// Read the record. Called once the directmap is up, before the first thing
/// that acts on a choice.
pub(crate) fn read_setup() {
    let kind = u64::from(MODULE_KIND_SETUP);
    let found = match module_bytes(MODULE_KIND_SETUP, SETUP_LEN as u64) {
        Some(raw) => Found::Record(raw),
        None if crate::syscall::microkernel::install_source_modules::find(kind).is_some() => {
            Found::Unreadable
        }
        None => Found::Nothing,
    };
    let (choices, refused) = taken(found);
    let mut l = Line::new();
    match (found, refused) {
        (Found::Nothing, _) => {
            l.str(b"[SETUP] no record from the loader; the boot profile decides")
        }
        (_, None) => l.str(b"[SETUP] choices taken from the loader"),
        (_, Some(why)) => {
            l.str(b"[SETUP] record refused, defaults used: ").str(why.name().as_bytes())
        }
    };
    l.end();
    CHOICES.call_once(|| choices);
    if !choices.serial() {
        crate::sys::serial::quiet();
    }
}

/// The choices of this boot; the defaults, with the network off, before they
/// are read.
pub fn setup() -> Choices {
    CHOICES.get().copied().unwrap_or(DEFAULTS)
}

/// Whether a network driver or service may start, by the profile and by the
/// choice both.
pub fn network_allowed() -> bool {
    boot_profile().network() && setup().network()
}

/// Whether this boot refuses anything but a hardened machine: the Hardened
/// entry, or the Hardened policy under any other.
pub fn hardened_boot() -> bool {
    boot_profile() == BootProfile::Hardened || setup().hardened()
}
