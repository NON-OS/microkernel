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

//! The eject notice: a DGON (`dgon_wire`) whose reason is 2. Firmware was
//! asked to eject the device, which waits for its holder; the device is
//! still there, and the driver that serves it stops it and gives it back.
//! A reader of DGON alone never takes it for a departure, as its parse
//! refuses a reason it does not define. Pure, and on its own, so a driver
//! mounts it by path with nothing it leaves unused; the proofs hold its
//! frame to that of `dgon_wire`, and its reason to the one the kernel sends
//! (`gone_notice.rs`).

/// The frame of a DGON: its tag, version and length.
const DGON_TAG: u32 = u32::from_le_bytes(*b"DGON");
const DGON_VERSION: u16 = 1;
const DGON_LEN: usize = 16;

/// Firmware is asked to eject the device: give it back.
pub const WHY_EJECT: u16 = 2;

/// The device id an eject notice names: only from sender 0, of exactly its
/// length, tag, version and reason; none for anything else.
pub fn dgon_eject(msg: &[u8], sender: u32) -> Option<u64> {
    let b: &[u8; DGON_LEN] = msg.try_into().ok()?;
    let tag = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let version = u16::from_le_bytes([b[4], b[5]]);
    let why = u16::from_le_bytes([b[6], b[7]]);
    let ok = sender == 0 && tag == DGON_TAG && version == DGON_VERSION && why == WHY_EJECT;
    let mut id = [0u8; 8];
    id.copy_from_slice(&b[8..]);
    ok.then_some(u64::from_le_bytes(id))
}
