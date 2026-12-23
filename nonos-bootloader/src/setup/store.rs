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

//! Where the saved settings live: one firmware variable, non-volatile and
//! for boot services only, and the TPM that seals it.

use uefi::table::boot::BootServices;
use uefi::table::runtime::{RuntimeServices, VariableAttributes};
use uefi::{cstr16, CStr16};

use super::saved::{self, Keeper, Loaded, Refused, LEN, SEALED_LEN};
use crate::boot_entry::NONOS_VENDOR;
use crate::handoff::types::setup::Choices;
use crate::security::{next_save, save_counter, seal_settings, tpm_present};

const NAME: &CStr16 = cstr16!("NonosSetup");

fn attributes() -> VariableAttributes {
    VariableAttributes::NON_VOLATILE | VariableAttributes::BOOTSERVICE_ACCESS
}

struct Machine<'a>(&'a BootServices);

impl Keeper for Machine<'_> {
    fn has_tpm(&self) -> bool {
        tpm_present(self.0)
    }

    fn seal(&mut self, data: &[u8; SEALED_LEN]) -> Option<[u8; 32]> {
        seal_settings(self.0, data)
    }

    fn counter(&mut self) -> Option<u64> {
        save_counter(self.0)
    }

    fn next(&mut self) -> Option<u64> {
        next_save(self.0)
    }
}

pub(super) fn load(bs: &BootServices, rt: &RuntimeServices) -> Loaded {
    let size = match rt.get_variable_size(NAME, &NONOS_VENDOR) {
        Ok(n) => n,
        Err(e) if e.status() == uefi::Status::NOT_FOUND => return Loaded::None,
        Err(_) => return Loaded::Refused(Refused::Shape),
    };
    if size > LEN {
        return Loaded::Refused(Refused::Shape);
    }
    let mut buf = [0u8; LEN];
    match rt.get_variable(NAME, &NONOS_VENDOR, &mut buf) {
        /* One a running system could write is not the one written here. */
        Ok((raw, a)) if a == attributes() => saved::load(&mut Machine(bs), Some(raw)),
        _ => Loaded::Refused(Refused::Shape),
    }
}

/// Keep `choices`: whether they are sealed, or None when nothing was saved.
/// The variable is read back, since firmware may report a write it dropped.
pub(super) fn save(bs: &BootServices, rt: &RuntimeServices, choices: &Choices) -> Option<bool> {
    let mut machine = Machine(bs);
    let record = saved::save(&mut machine, choices)?;
    /* Attributes change only on a new variable, so an odd one goes first. */
    if rt.get_variable(NAME, &NONOS_VENDOR, &mut [0u8; LEN]).is_ok_and(|(_, a)| a != attributes()) {
        let _ = rt.delete_variable(NAME, &NONOS_VENDOR);
    }
    rt.set_variable(NAME, &NONOS_VENDOR, attributes(), &record).ok()?;
    match load(bs, rt) {
        Loaded::Kept { choices: back, sealed } if back == *choices => Some(sealed),
        _ => None,
    }
}
