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

//! net.tcp's calls to net.ip against replies made by hand: a reply is
//! taken only with net.ip's magic and version, for the op that was asked
//! and with no error; the config is read at its length and offset; and a
//! polled packet is taken only as a whole IPv4 TCP packet.

use crate::ip_client::{poll_segment, read_ipv4, send_segment};
use crate::peer::fresh;

const MAGIC: u32 = 0x4E49_5034;

fn reply(magic: u32, version: u16, op: u16, errno: u16, body: &[u8]) -> Vec<u8> {
    let mut r = magic.to_le_bytes().to_vec();
    r.extend_from_slice(&version.to_le_bytes());
    r.extend_from_slice(&op.to_le_bytes());
    r.extend_from_slice(&errno.to_le_bytes());
    r.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    r.extend_from_slice(&(body.len() as u32).to_le_bytes());
    r.extend_from_slice(body);
    r
}

/// `r` with its length field stating `len`, whatever it carries.
fn stated(mut r: Vec<u8>, len: u32) -> Vec<u8> {
    r[16..20].copy_from_slice(&len.to_le_bytes());
    r
}

fn answer(r: Vec<u8>) {
    nonos_libc::set_responder(move |_, _| r.clone());
}

fn config(ip: [u8; 4]) -> Vec<u8> {
    let mut b = vec![0u8; 17];
    b[6..10].copy_from_slice(&ip);
    b
}

#[test]
fn the_config_is_taken_only_from_a_whole_answer_to_its_own_op() {
    let _g = fresh();
    let ip = [10, 0, 2, 15];
    answer(reply(MAGIC, 1, 2, 0, &config(ip)));
    assert!(read_ipv4(1).ok() == Some(ip));
    for bad in [
        reply(MAGIC, 1, 5, 0, &config(ip)),
        reply(MAGIC, 1, 2, 0, &config(ip)[..16]),
        reply(MAGIC, 1, 2, 3, &config(ip)),
        reply(MAGIC ^ 1, 1, 2, 0, &config(ip)),
        reply(MAGIC, 2, 2, 0, &config(ip)),
    ] {
        answer(bad);
        assert!(read_ipv4(1).is_err());
    }
}

fn packet(proto: u8) -> Vec<u8> {
    let mut b = vec![93, 184, 216, 34, 10, 0, 2, 15, proto];
    b.extend_from_slice(b"segment");
    b
}

#[test]
fn a_polled_packet_is_taken_only_whole_and_as_tcp() {
    let _g = fresh();
    answer(reply(MAGIC, 1, 5, 0, &packet(6)));
    let p = poll_segment(1).ok().expect("a packet");
    assert_eq!(
        (p.src, p.dst, p.segment.as_slice()),
        ([93, 184, 216, 34], [10, 0, 2, 15], &b"segment"[..])
    );
    for bad in [
        reply(MAGIC, 1, 4, 0, &packet(6)),
        reply(MAGIC, 1, 5, 3, &packet(6)),
        reply(MAGIC, 1, 5, 0, &packet(6)[..8]),
        stated(reply(MAGIC, 1, 5, 0, &packet(6)), 8),
        reply(MAGIC, 1, 5, 0, &packet(17)),
    ] {
        answer(bad);
        assert!(poll_segment(1).is_err());
    }
}

#[test]
fn a_send_is_taken_only_from_an_answer_to_it_with_no_error() {
    let _g = fresh();
    answer(reply(MAGIC, 1, 4, 0, &[]));
    assert!(send_segment(1, [93, 184, 216, 34], b"seg").is_ok());
    for bad in [reply(MAGIC, 1, 5, 0, &[]), reply(MAGIC, 1, 4, 5, &[])] {
        answer(bad);
        assert!(send_segment(1, [93, 184, 216, 34], b"seg").is_err());
    }
}
