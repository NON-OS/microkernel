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

//! The control frame that passes Super and an arrow on to the window that
//! has focus (OP_SNAP_SELF of app_skeleton runner/control_frame.rs, hand-synced
//! as the place frame of scene/frame.rs is): NCTL, version 1, op 3, then the
//! side word, u32 little-endian. Pure.

/// The length of the frame: the 8-byte control header and the side word.
pub const SNAP_LEN: usize = 12;
const CONTROL_MAGIC: u32 = u32::from_le_bytes(*b"NCTL");
const CONTROL_VERSION: u16 = 1;
const OP_SNAP_SELF: u16 = 3;

/// The frame that puts a window on `side` (1 left, 2 right, 3 full screen,
/// 4 back), hand-synced with the app's reader as the place frame is.
pub fn snap_frame(side: u32) -> [u8; SNAP_LEN] {
    let mut frame = [0u8; SNAP_LEN];
    frame[0..4].copy_from_slice(&CONTROL_MAGIC.to_le_bytes());
    frame[4..6].copy_from_slice(&CONTROL_VERSION.to_le_bytes());
    frame[6..8].copy_from_slice(&OP_SNAP_SELF.to_le_bytes());
    frame[8..12].copy_from_slice(&side.to_le_bytes());
    frame
}
