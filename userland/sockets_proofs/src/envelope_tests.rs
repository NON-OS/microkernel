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

//! A reply from net.core shorter than its own header says is refused. A
//! 20-byte reply claiming one payload byte was accepted, and the zero left in
//! the receive buffer was returned as that byte.

use nonos_libc::{serial, set_responder};

use crate::clients::tcp;

const NTCP: u32 = 0x4E54_4350;

fn header(op: u16, errno: u16, len: u32) -> Vec<u8> {
    let mut r = vec![0u8; 20];
    r[0..4].copy_from_slice(&NTCP.to_le_bytes());
    r[4..6].copy_from_slice(&1u16.to_le_bytes());
    r[6..8].copy_from_slice(&op.to_le_bytes());
    r[8..10].copy_from_slice(&errno.to_le_bytes());
    r[16..20].copy_from_slice(&len.to_le_bytes());
    r
}

fn answer(reply: Vec<u8>) {
    set_responder(move |_, _| reply.clone());
}

/// A whole header naming one byte that never came.
#[test]
fn a_header_naming_a_byte_it_does_not_carry_is_refused() {
    let _s = serial();
    answer(header(10, 0, 1));
    assert!(tcp::poll(1, 41).is_err());
}

/// Cut anywhere inside the header, a reply is refused too.
#[test]
fn a_reply_cut_inside_its_header_is_refused() {
    let _s = serial();
    let mut whole = header(10, 0, 1);
    whole.push(0x05);
    for cut in 0..whole.len() {
        answer(whole[..cut].to_vec());
        assert!(tcp::poll(1, 41).is_err(), "accepted a reply cut to {cut} bytes");
    }
}

/// The whole reply still reads as it always did.
#[test]
fn the_whole_reply_still_reads() {
    let _s = serial();
    let mut whole = header(10, 0, 1);
    whole.push(0x05);
    answer(whole);
    assert_eq!(tcp::poll(1, 41), Ok(0x05));
}

/// A RECV whose payload was cut short is refused instead of padded: the
/// stream must never see bytes the peer did not send.
#[test]
fn a_recv_cut_short_never_pads_the_stream() {
    let _s = serial();
    let mut cut = header(6, 0, 8);
    cut.extend_from_slice(b"abc");
    answer(cut);
    let mut out = [0xEEu8; 8];
    assert!(tcp::recv(1, 41, &mut out).is_err());
}
