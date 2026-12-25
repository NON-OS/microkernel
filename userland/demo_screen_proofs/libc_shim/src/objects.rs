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

//! No object table on the host: making a notification is refused, so the
//! switch probe of the bench reports that nothing was measured, and no
//! signal or wait reaches anything.

pub use call_refusal::{call_refusal, ObjectCall};

/// The words of nonos_libc for a refusal, its own files.
#[path = "../../../libc/src/caps/call_refusal.rs"]
mod call_refusal;
#[path = "../../../libc/src/caps/refusal_words.rs"]
mod refusal_words;

const ENOSYS: i64 = -38;
const EBADF: i64 = -9;

pub const KIND_NOTIFICATION: u8 = 4;

pub fn object_new(_kind: u8, _dst: u32) -> i64 {
    ENOSYS
}

pub fn cap_delete(_slot: u32) -> i64 {
    EBADF
}

pub fn ntf_signal(_n: u32, _bits: u64) -> i64 {
    EBADF
}

pub fn ntf_wait(_n: u32, _timeout_ns: u64) -> Result<u64, i64> {
    Err(EBADF)
}
