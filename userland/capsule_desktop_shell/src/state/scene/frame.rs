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

//! The control frame that asks an app to place its own window (OP_PLACE_SELF
//! of app_skeleton runner/control_frame.rs, hand-synced as the focus frame of
//! server/handlers/launcher_request/frame.rs is): NCTL, version 1, op 2, then
//! x, y, width and height, u32 little-endian. Pure.

use super::parse::Rect;

/// The length of the frame: the 8-byte control header and four words.
pub const PLACE_LEN: usize = 24;
const CONTROL_MAGIC: u32 = u32::from_le_bytes(*b"NCTL");
const CONTROL_VERSION: u16 = 1;
const OP_PLACE_SELF: u16 = 2;

/// The frame that places a window at `rect`.
pub fn place_frame(rect: Rect) -> [u8; PLACE_LEN] {
    let mut frame = [0u8; PLACE_LEN];
    frame[0..4].copy_from_slice(&CONTROL_MAGIC.to_le_bytes());
    frame[4..6].copy_from_slice(&CONTROL_VERSION.to_le_bytes());
    frame[6..8].copy_from_slice(&OP_PLACE_SELF.to_le_bytes());
    for (slot, word) in frame[8..].chunks_exact_mut(4).zip([rect.x, rect.y, rect.w, rect.h]) {
        slot.copy_from_slice(&word.to_le_bytes());
    }
    frame
}
