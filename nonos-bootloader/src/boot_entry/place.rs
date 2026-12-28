// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The loader's own Boot#### entry on a fixed disk. Firmware measures every
//! boot option it tries into PCR 4, so a disk reached only after a failed
//! option would start each boot with a PCR 4 no approval covers. The first
//! time this loader boots from a fixed disk with no option of its own, it
//! creates one, reads it back, puts it first in BootOrder, reads that back,
//! and only then records that for its own device path; after the record it
//! never writes an option or the order again for that path, and it never
//! touches or removes another option. Nothing is removed at any step, so a
//! reset between two writes leaves what was there and what was added: an
//! option left out of the order is put in it on the next boot, and the
//! firmware's own entry for the disk, its default path, is never touched.

use alloc::format;
use alloc::vec::Vec;
use uefi::prelude::*;

use super::boot_order::{bytes, free_number, parse, prepend};
use super::load_option::{encode, file_path_list, DESCRIPTION};
use super::own_path::{fixed_disk, own_path};
use super::own_rule::{boots_own, choose, plan, why_create, Found, Plan};
use super::record::{record, records_path};
use super::vars;
use crate::log::logger::{log_info_st, log_warn_st};

pub fn place_own_entry(st: &mut SystemTable<Boot>) {
    if !fixed_disk(st.boot_services()) {
        return;
    }
    let Some(own) = own_path(st.boot_services()) else {
        return;
    };
    let rt = st.runtime_services();
    let stored = vars::record(rt);
    let recorded = stored.as_deref().is_some_and(|stored| records_path(stored, &own));
    let used = if recorded { Vec::new() } else { vars::boot_numbers(rt) };
    let order = parse(&vars::boot_order(rt));
    let mine = encode(&DESCRIPTION, &own);
    let found: Vec<Found> = used
        .iter()
        .copied()
        .filter_map(|n| {
            let option = vars::boot_option(rt, n)?;
            let boots = file_path_list(&option).is_some_and(|list| boots_own(list, &own));
            let ours = mine.as_deref() == Some(&option[..]);
            let (ordered, first) = (order.contains(&n), order.first() == Some(&n));
            boots.then_some(Found { number: n, ours, ordered, first })
        })
        .collect();
    match plan(recorded, choose(&found)) {
        Plan::Nothing => {}
        Plan::Mark(n) => {
            vars::write_record(rt, &record(n, &own));
        }
        Plan::Place(n) => {
            place(st, &own, n, "placed first: a reset had left it out of the boot order")
        }
        Plan::CreateAndPlace => create_and_place(st, &own, &used, why_create(stored.as_deref())),
    }
}

fn create_and_place(st: &mut SystemTable<Boot>, own: &[u8], used: &[u16], why: &str) {
    let rt = st.runtime_services();
    let (Some(number), Some(option)) = (free_number(used), encode(&DESCRIPTION, own)) else {
        return;
    };
    // Read back: firmware may report a write it dropped.
    let made = vars::write_boot_option(rt, number, &option)
        && vars::boot_option(rt, number).as_deref() == Some(&option[..]);
    if !made {
        return log_warn_st(st, "boot", "boot entry: firmware did not keep the new option");
    }
    place(st, own, number, &format!("created and placed first: {why}"));
}

/// Option `number`, which boots this loader, first in BootOrder, read back,
/// then the record.
fn place(st: &mut SystemTable<Boot>, own: &[u8], number: u16, said: &str) {
    let rt = st.runtime_services();
    let order = prepend(&parse(&vars::boot_order(rt)), number);
    let ordered = vars::write_boot_order(rt, &bytes(&order))
        && parse(&vars::boot_order(rt)).first() == Some(&number);
    if !ordered {
        return log_warn_st(st, "boot", "boot entry: firmware did not keep the boot order");
    }
    if vars::write_record(rt, &record(number, own)) {
        log_info_st(st, "boot", &format!("boot entry Boot{:04X} NØNOS {said}", number));
    } else {
        log_warn_st(st, "boot", "boot entry: firmware refused a variable write");
    }
}
