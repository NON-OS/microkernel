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

/// Version 2; the kernel refuses any other (types/rollback_rule.rs there).
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RollbackRecord {
    /// The signed rollback index of the kernel the loader verified.
    pub index: u64,
    /// The floor the index was held against.
    pub floor: u64,
    /// ROLLBACK_STATE_*: where the floor was kept.
    pub state: u8,
    /// ROLLBACK_SCHEME_*: the signatures the image carried and passed.
    pub scheme: u8,
    pub version: u8,
    /// ROLLBACK_KEY_*: the class of key that signed the image.
    pub key_class: u8,
    pub reserved: [u8; 4],
}

pub const ROLLBACK_LEN: usize = 24;
pub const ROLLBACK_VERSION: u8 = 2;
pub const MODULE_KIND_ROLLBACK: u32 = 9;

pub const ROLLBACK_STATE_UNPROTECTED: u8 = 0;
pub const ROLLBACK_STATE_DISK: u8 = 1;
pub const ROLLBACK_STATE_TPM: u8 = 2;

pub const ROLLBACK_SCHEME_UNREPORTED: u8 = 0;
pub const ROLLBACK_SCHEME_ED25519: u8 = 1;
pub const ROLLBACK_SCHEME_MLDSA65: u8 = 2;
pub const ROLLBACK_SCHEME_BOTH: u8 = 3;

pub const ROLLBACK_KEY_UNREPORTED: u8 = 0;
pub const ROLLBACK_KEY_RELEASE: u8 = 1;
pub const ROLLBACK_KEY_DEVELOPMENT: u8 = 2;

const _: () = assert!(core::mem::size_of::<RollbackRecord>() == ROLLBACK_LEN);

/// The record's module, in loader memory the kernel never gives its
/// allocator; none when the image carried no rollback index.
pub fn rollback_module(accepted: Option<u64>) -> Module {
    match accepted {
        Some(index) => Module {
            base: Box::leak(Box::new(RollbackRecord {
                index,
                version: ROLLBACK_VERSION,
                ..RollbackRecord::default()
            })) as *const _ as u64,
            size: ROLLBACK_LEN as u64,
            kind: MODULE_KIND_ROLLBACK,
            reserved: 0,
        },
        None => Module::default(),
    }
}
