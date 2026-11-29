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

//! The NV commands on the protected pair. Writes are authorized by a policy
//! session (authorize.rs); reads by the index itself with the empty
//! password, as the kernel reads. Pure.

extern crate alloc;

use alloc::vec::Vec;

use super::wire::{auth_area, frame, tpm2b, TPM_RS_PW, TPM_ST_SESSIONS};

const TPM_CC_NV_INCREMENT: u32 = 0x0000_0134;
const TPM_CC_NV_WRITE: u32 = 0x0000_0137;
const TPM_CC_NV_WRITE_LOCK: u32 = 0x0000_0138;
const TPM_CC_NV_READ: u32 = 0x0000_014E;

fn on_index(cc: u32, index: u32, session: u32, params: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(8 + 13 + params.len());
    body.extend_from_slice(&index.to_be_bytes());
    body.extend_from_slice(&index.to_be_bytes());
    auth_area(&mut body, session);
    body.extend_from_slice(params);
    frame(TPM_ST_SESSIONS, cc, &body)
}

pub fn increment(index: u32, session: u32) -> Vec<u8> {
    on_index(TPM_CC_NV_INCREMENT, index, session, &[])
}

/// The 8-byte `value` at offset 0.
pub fn write(index: u32, value: u64, session: u32) -> Vec<u8> {
    let mut params = Vec::with_capacity(12);
    tpm2b(&mut params, &value.to_be_bytes());
    params.extend_from_slice(&0u16.to_be_bytes());
    on_index(TPM_CC_NV_WRITE, index, session, &params)
}

pub fn write_lock(index: u32, session: u32) -> Vec<u8> {
    on_index(TPM_CC_NV_WRITE_LOCK, index, session, &[])
}

/// 8 bytes from offset 0, authorized by the index with the empty password.
pub fn read(index: u32) -> Vec<u8> {
    let mut params = Vec::with_capacity(4);
    params.extend_from_slice(&8u16.to_be_bytes());
    params.extend_from_slice(&0u16.to_be_bytes());
    on_index(TPM_CC_NV_READ, index, TPM_RS_PW, &params)
}
