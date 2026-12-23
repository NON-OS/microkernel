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
use uefi::table::runtime::RuntimeServices;
use uefi::{cstr16, CStr16};

use super::saved::{self, Keeper, Keeping, Loaded, Refused, Settings, Unsaved, SEALED_LEN};
use crate::boot_entry::kept::{keep, Variable, KEPT};
use crate::boot_entry::{Own, NONOS_VENDOR};
use crate::log::logger::log_warn;
use crate::security::{
    begin_saves, count_save, mark_saved, save_counter, saved_mark, seal_settings, tpm_present, Mark,
};

const NAME: &CStr16 = cstr16!("NonosSetup");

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

    fn begin(&mut self) -> Option<u64> {
        begin_saves(self.0)
    }

    fn next(&mut self) -> Option<u64> {
        count_save(self.0)
    }

    fn marked(&mut self) -> bool {
        saved_mark(self.0) == Mark::Set
    }

    fn mark(&mut self) {
        if !mark_saved(self.0) {
            log_warn(
                "setup",
                "the TPM keeps no mark of the save: deleted settings would not be noticed",
            );
        }
    }
}

pub(super) fn load(bs: &BootServices, rt: &RuntimeServices) -> Loaded {
    match rt.get_variable_size(NAME, &NONOS_VENDOR) {
        Err(e) if e.status() == uefi::Status::NOT_FOUND => {
            return saved::load(&mut Machine(bs), None)
        }
        Err(_) => return Loaded::refused(Refused::Shape, &[]),
        Ok(_) => {}
    }
    match Own(rt, NAME).get() {
        Some((raw, KEPT)) => saved::load(&mut Machine(bs), Some(&raw)),
        /* One a running system could write is not the one written here. */
        Some((raw, _)) => Loaded::refused(Refused::Shape, &raw),
        None => Loaded::refused(Refused::Shape, &[]),
    }
}

/// What a save would come to here.
pub(super) fn keeping(bs: &BootServices) -> Keeping {
    Keeping::of(&mut Machine(bs))
}

/// Whether deleted settings would be noticed here: the TPM can keep the mark.
pub(super) fn notices(bs: &BootServices) -> bool {
    tpm_present(bs) && matches!(saved_mark(bs), Mark::Ready | Mark::Set)
}

/// Keep `settings`; whether they are sealed, or what of it did not hold.
pub(super) fn save(
    bs: &BootServices,
    rt: &RuntimeServices,
    settings: &Settings,
) -> Result<bool, Unsaved> {
    saved::save(&mut Machine(bs), settings, |record| keep(&mut Own(rt, NAME), record))
}

/// Leave no record that a later boot would take: this one goes, and the
/// counter moves past it.
pub(super) fn give_up(bs: &BootServices, rt: &RuntimeServices) {
    if Own(rt, NAME).get().is_none() {
        return;
    }
    let deleted = Own(rt, NAME).delete();
    let counted = count_save(bs).is_some();
    if !deleted && !counted {
        log_warn("setup", "the saved settings could not be given up");
    }
}
