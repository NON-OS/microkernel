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
use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::ipc_call;

use crate::clients::wait::CALL_WAIT_MS;

use super::constants::{HDR_LEN, MAGIC, OP_SCENE_SUBMIT, SCENE_REQ_LEN, VERSION};
use super::status;

/// Where a surface sits in the scene: its rect and its band.
pub struct Placement {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub z: u32,
}

pub fn push_scene_submit(
    port: u32,
    request_id: u32,
    surface_handle: u64,
    at: &Placement,
) -> Result<(), i32> {
    let mut tx = Vec::with_capacity(HDR_LEN + SCENE_REQ_LEN);
    tx.extend_from_slice(&MAGIC.to_le_bytes());
    tx.extend_from_slice(&VERSION.to_le_bytes());
    tx.extend_from_slice(&OP_SCENE_SUBMIT.to_le_bytes());
    tx.extend_from_slice(&0u16.to_le_bytes());
    tx.extend_from_slice(&0u16.to_le_bytes());
    tx.extend_from_slice(&request_id.to_le_bytes());
    tx.extend_from_slice(&(SCENE_REQ_LEN as u32).to_le_bytes());
    tx.extend_from_slice(&surface_handle.to_le_bytes());
    tx.extend_from_slice(&at.x.to_le_bytes());
    tx.extend_from_slice(&at.y.to_le_bytes());
    tx.extend_from_slice(&at.width.to_le_bytes());
    tx.extend_from_slice(&at.height.to_le_bytes());
    tx.extend_from_slice(&at.z.to_le_bytes());
    tx.extend_from_slice(&0u32.to_le_bytes());

    let mut rx = vec![0u8; HDR_LEN + 4];
    let rc = ipc_call(port as u64, &tx, &mut rx[..], CALL_WAIT_MS);
    status::check(rc, &rx)
}
