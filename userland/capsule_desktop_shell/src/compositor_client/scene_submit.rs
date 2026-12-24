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

use super::wire::call;

const OP: u16 = 0x0002;
const BODY_LEN: usize = 32;

/// The flag that marks a layer of the trusted band as the lock screen: the
/// compositor draws nothing under it but the wallpaper (its
/// `state/curtain_rule.rs`).
const CURTAIN: u32 = 1;

pub fn push_scene_submit(
    compositor_port: u32,
    request_id: u32,
    surface_handle: u64,
    place: (u32, u32, u32, u32),
    z: u32,
) -> Result<(), &'static str> {
    push_scene_submit_as(compositor_port, request_id, surface_handle, place, (z, false))
}

/// The same, the layer marked as the lock screen when `curtain`.
pub fn push_scene_submit_as(
    compositor_port: u32,
    request_id: u32,
    surface_handle: u64,
    (x, y, width, height): (u32, u32, u32, u32),
    (z, curtain): (u32, bool),
) -> Result<(), &'static str> {
    let mut body = [0u8; BODY_LEN];
    body[0..8].copy_from_slice(&surface_handle.to_le_bytes());
    body[8..12].copy_from_slice(&x.to_le_bytes());
    body[12..16].copy_from_slice(&y.to_le_bytes());
    body[16..20].copy_from_slice(&width.to_le_bytes());
    body[20..24].copy_from_slice(&height.to_le_bytes());
    body[24..28].copy_from_slice(&z.to_le_bytes());
    body[28..32].copy_from_slice(&(if curtain { CURTAIN } else { 0 }).to_le_bytes());
    let status = call(compositor_port, OP, request_id, &body)?;
    if status != 0 {
        return Err("compositor rejected scene_submit");
    }
    Ok(())
}
