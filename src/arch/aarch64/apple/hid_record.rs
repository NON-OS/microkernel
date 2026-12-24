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

//! A record of the HID relay on the wire, as hid_relay.rs writes it and the
//! HID capsule reads it: kind (1 descriptor, 2 report, 4 feature report),
//! interface, length le16, sequence le32, then the bytes.

pub const HDR: usize = 8;
/// The longest the bytes of a record may be: the body of a transport packet.
pub const BYTES_MAX: usize = 0xfffc;
pub const KIND_DESCRIPTOR: u8 = 1;
pub const KIND_REPORT: u8 = 2;
/// A feature report the kernel asked the interface for, its ID first.
pub const KIND_FEATURE: u8 = 4;

/// A record as the reader takes it: (kind, interface, sequence, bytes), or
/// None for one out of form.
pub fn record(r: &[u8]) -> Option<(u8, u8, u32, &[u8])> {
    let h = r.get(..HDR)?;
    let len = usize::from(u16::from_le_bytes([h[2], h[3]]));
    if !matches!(h[0], KIND_DESCRIPTOR | KIND_REPORT | KIND_FEATURE) || len > BYTES_MAX {
        return None;
    }
    let seq = u32::from_le_bytes([h[4], h[5], h[6], h[7]]);
    Some((h[0], h[1], seq, r.get(HDR..HDR + len)?))
}
