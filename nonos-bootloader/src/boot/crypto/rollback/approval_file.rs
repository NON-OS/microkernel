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

//! The floor's approvals file, `\EFI\nonos\floor.approval`, read once a boot
//! and kept: the floor is read and then raised, and the handoff gives the
//! same bytes to an installer (entry/floor_approval.rs). A medium without
//! the file has none; that is said by the floor's own lines, never as a
//! file error.

extern crate alloc;

use alloc::vec::Vec;

use spin::Once;
use uefi::prelude::*;

use crate::loader::file::{file_exists, load_file_from_esp};

static FILE: Once<Option<&'static [u8]>> = Once::new();

pub fn floor_approval_file(st: &SystemTable<Boot>) -> Option<&'static [u8]> {
    *FILE.call_once(|| {
        let path = uefi::cstr16!("\\EFI\\nonos\\floor.approval");
        if !file_exists(st, path) {
            return None;
        }
        load_file_from_esp(st, path).ok().map(|bytes| &*Vec::leak(bytes))
    })
}
