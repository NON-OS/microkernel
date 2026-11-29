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

//! The rollback index this boot accepted, for the volume service, which keeps
//! the highest one in the data volume's floor shadow (NKA-2026-006). It rides
//! the module table as one more record, so the handoff's size and version
//! stay as they are; the kernel's `RollbackRecord` matches it byte for byte.

extern crate alloc;

use alloc::boxed::Box;

use super::system::Module;

/// The signed rollback index of the kernel this loader verified and boots.
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RollbackRecord {
    pub index: u64,
}

pub const ROLLBACK_LEN: usize = 8;
pub const MODULE_KIND_ROLLBACK: u32 = 9;

const _: () = assert!(core::mem::size_of::<RollbackRecord>() == ROLLBACK_LEN);

/// The record's module, in loader memory the kernel never gives its
/// allocator; none when the image carried no rollback index.
pub fn rollback_module(accepted: Option<u64>) -> Module {
    match accepted {
        Some(index) => Module {
            base: Box::leak(Box::new(RollbackRecord { index })) as *const _ as u64,
            size: ROLLBACK_LEN as u64,
            kind: MODULE_KIND_ROLLBACK,
            reserved: 0,
        },
        None => Module::default(),
    }
}
