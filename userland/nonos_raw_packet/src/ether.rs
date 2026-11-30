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
//! Raw packets for net.raw, read strictly: every reader returns `Bad` on
//! Ethernet II frames (IEEE 802.3, DIX): addresses and the ethertype, one
//! 802.1Q tag stepped over. The frame check sequence is the card's to
//! strip; a length in place of a type (802.3 with LLC) is not carried here.

use crate::Bad;

pub const HEADER: usize = 14;
pub const IPV4: u16 = 0x0800;
pub const ARP: u16 = 0x0806;
const VLAN: u16 = 0x8100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub dst: [u8; 6],
    pub src: [u8; 6],
    pub ethertype: u16,
    /// Where the payload starts: 14, or 18 past one VLAN tag.
    pub payload_at: usize,
}

pub fn parse(f: &[u8]) -> Result<Frame, Bad> {
    let b = f.get(..HEADER).ok_or(Bad::Short)?;
    let mut ethertype = u16::from_be_bytes([b[12], b[13]]);
    let mut payload_at = HEADER;
    if ethertype == VLAN {
        let t = f.get(16..18).ok_or(Bad::Short)?;
        ethertype = u16::from_be_bytes([t[0], t[1]]);
        payload_at = 18;
    }
    if ethertype < 0x0600 {
        return Err(Bad::Field);
    }
    let mut dst = [0u8; 6];
    let mut src = [0u8; 6];
    dst.copy_from_slice(&b[0..6]);
    src.copy_from_slice(&b[6..12]);
    Ok(Frame { dst, src, ethertype, payload_at })
}

/// Write a 14-byte header into `out`: its length, or None when short.
pub fn write(out: &mut [u8], dst: [u8; 6], src: [u8; 6], ethertype: u16) -> Option<usize> {
    let h = out.get_mut(..HEADER)?;
    h[0..6].copy_from_slice(&dst);
    h[6..12].copy_from_slice(&src);
    h[12..14].copy_from_slice(&ethertype.to_be_bytes());
    Some(HEADER)
}
