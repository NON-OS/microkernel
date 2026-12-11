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

//! The documented reading of a notification that cdc_ecm_notice holds the
//! driver to (CDC 1.2, 6.3, as ecm/notice.rs states it), and what one look
//! at the endpoint arms.

use super::*;

/// What `n` says to interface `comm`: nothing from a notification short of
/// its header, not from an interface (A1h), naming another interface, or
/// not exactly its header and wLength bytes long; nothing from a
/// NETWORK_CONNECTION that carries data or a wValue past 1, nor from a
/// CONNECTION_SPEED_CHANGE that is not two 32-bit rates; any other kind,
/// well formed, is no use but no fault.
pub fn documented(n: &[u8], comm: u8) -> Option<Notice> {
    if n.len() < 8 || n[0] != 0xA1 {
        return None;
    }
    let field = |at: usize| u16::from_le_bytes([n[at], n[at + 1]]);
    if field(4) != u16::from(comm) || n.len() != 8 + usize::from(field(6)) {
        return None;
    }
    match n[1] {
        0x00 if field(6) == 0 && field(2) <= 1 => Some(Notice::Link(field(2) == 1)),
        0x2A if field(6) == 8 => Some(Notice::Speed),
        0x00 | 0x2A => None,
        _ => Some(Notice::Other),
    }
}

/// One look arms one packet of the endpoint, at least a byte and at most a
/// header and a speed change (16 bytes).
pub fn armed_for(max_packet: u16) -> usize {
    usize::from(max_packet).clamp(1, 16)
}

/// An interrupt endpoint descriptor wMaxPacketSize as USB bounds it: no
/// reserved bits, never three added transactions, 1 to 1024 bytes.
pub fn sound(raw: u16) -> bool {
    raw >> 13 == 0 && (raw >> 11) & 3 != 3 && (1..=1024).contains(&(raw & 0x07FF))
}

/// A notification steered toward the shapes the reader tells apart: from
/// an interface, to `comm`, wLength the bytes after the header, unless a
/// bit of `ctl` breaks one of them; bits 7:6 are the high byte of wValue.
pub fn shaped(ctl: u8, kind: u8, value: u8, comm: u8, body: &[u8]) -> Vec<u8> {
    let from = if ctl & 2 == 0 { 0xA1 } else { ctl };
    let to = if ctl & 4 == 0 { comm } else { comm ^ (ctl >> 3 & 7) };
    let len = body.len() as u16 ^ if ctl & 8 == 0 { 0 } else { u16::from(value) };
    let mut n = vec![from, kind, value, ctl >> 6, to, 0];
    n.extend(len.to_le_bytes());
    n.extend(body);
    n
}
