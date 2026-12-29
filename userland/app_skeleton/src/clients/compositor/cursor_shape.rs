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
use crate::wire::{call_status_again, NCMP_MAGIC};

const OP: u16 = 0x0018; // OP_CURSOR_SHAPE
const BODY_LEN: usize = 16;

/// Ask for the pointer's shape `code` (compositor frame_pacer/cursor_shapes.rs)
/// over this process's own surface `surface_handle`.
pub fn cursor_shape(
    port: u32,
    request_id: u32,
    surface_handle: u64,
    code: u8,
) -> Result<(), &'static str> {
    let mut body = [0u8; BODY_LEN];
    body[0..8].copy_from_slice(&surface_handle.to_le_bytes());
    body[8..12].copy_from_slice(&(code as u32).to_le_bytes());
    let status = call_status_again(port, NCMP_MAGIC, OP, request_id, &body)?;
    if status != 0 {
        return Err("compositor rejected cursor_shape");
    }
    Ok(())
}
