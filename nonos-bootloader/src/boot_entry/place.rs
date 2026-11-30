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
//! creates one, puts it first in BootOrder and records that for its own
//! device path; after the record it never writes an option or the order
//! again for that path, and it never touches another option. The writes go in that order, so a reset between
//! them leaves an option that the next boot finds and records.

use alloc::format;
use alloc::vec::Vec;
use uefi::prelude::*;

use super::boot_order::{bytes, free_number, parse, prepend};
use super::load_option::{encode, file_path_list, DESCRIPTION};
use super::own_path::{fixed_disk, own_path};
use super::own_rule::{boots_own, plan, Plan};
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
    let recorded = vars::record(rt).is_some_and(|stored| records_path(&stored, &own));
    let used = if recorded { Vec::new() } else { vars::boot_numbers(rt) };
    let found = used.iter().copied().find(|&n| {
        vars::boot_option(rt, n).is_some_and(|option| file_path_list(&option).is_some_and(|list| boots_own(list, &own)))
    });
    match plan(recorded, found) {
        Plan::Nothing => {}
        Plan::Mark(n) => {
            vars::write_record(rt, &record(n, &own));
        }
        Plan::CreateAndPlace => create_and_place(st, &own, &used),
    }
}

fn create_and_place(st: &mut SystemTable<Boot>, own: &[u8], used: &[u16]) {
    let rt = st.runtime_services();
    let (Some(number), Some(option)) = (free_number(used), encode(&DESCRIPTION, own)) else {
        return;
    };
    let order = prepend(&parse(&vars::boot_order(rt)), number);
    let placed = vars::write_boot_option(rt, number, &option)
        && vars::write_boot_order(rt, &bytes(&order))
        && vars::write_record(rt, &record(number, own));
    if placed {
        log_info_st(st, "boot", &format!("boot entry Boot{:04X} NØNOS created and placed first", number));
    } else {
        log_warn_st(st, "boot", "boot entry: firmware refused a variable write");
    }
}
