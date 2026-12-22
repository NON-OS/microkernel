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

//! What the gateway link refuses rather than reads: a fragment, an opcode
//! it does not know, a control frame past 125 bytes and the 64-bit length
//! form; and that a masked frame is read unmasked.

use crate::ws_frame::parse::next;
use crate::ws_frame::read::E_BAD_FRAME;
use crate::ws_frame::types::FrameKind;

fn read(bytes: &[u8]) -> Result<Option<(FrameKind, Vec<u8>)>, u16> {
    let mut out = [0u8; 256];
    let mut ctrl = [0u8; 125];
    next(bytes, &mut out, &mut ctrl).map(|f| f.map(|f| (f.kind, out[..f.len].to_vec())))
}

#[test]
fn a_frame_without_fin_is_refused() {
    assert!(matches!(read(&[0x82, 1, 7]), Ok(Some((FrameKind::Binary, _)))), "FIN set");
    assert_eq!(read(&[0x02, 1, 7]).err(), Some(E_BAD_FRAME), "FIN clear");
}

#[test]
fn an_unknown_opcode_is_refused() {
    for op in [3u8, 7, 11, 15] {
        assert_eq!(read(&[0x80 | op, 0]).err(), Some(E_BAD_FRAME), "opcode {op}");
    }
}

#[test]
fn a_ping_past_125_bytes_is_refused() {
    let mut ping = vec![0x89, 126, 0, 126];
    ping.extend_from_slice(&[0u8; 126]);
    assert_eq!(read(&ping).err(), Some(E_BAD_FRAME));
}

#[test]
fn the_64_bit_length_form_is_refused() {
    let mut f = vec![0x82, 127];
    f.extend_from_slice(&[0u8; 8]);
    f.push(1);
    assert_eq!(read(&f).err(), Some(E_BAD_FRAME));
}

#[test]
fn a_masked_frame_is_read_unmasked() {
    let mask = [0x12, 0x34, 0x56, 0x78];
    let plain = b"hello";
    let mut f = vec![0x81, 0x80 | plain.len() as u8];
    f.extend_from_slice(&mask);
    f.extend(plain.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    assert!(matches!(read(&f), Ok(Some((FrameKind::Text, ref p))) if p == plain));
}
