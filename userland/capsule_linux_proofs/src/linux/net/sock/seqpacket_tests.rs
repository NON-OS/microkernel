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

//! Real socket-table behavior for the two ends of a local packet pair.

use super::{pair::pair_proto, Domain, Proto, Socks};
use crate::linux::abi::errno::{EAGAIN, EMSGSIZE, EPIPE};

const HOLDER: u32 = 1;

fn pair(table: &mut Socks) -> (u32, u32) {
    let proto = pair_proto(5).expect("sequenced packet socket type");
    assert!(matches!(proto, Proto::SeqPacket));
    assert_eq!(proto.socket_type(), 5);
    table.pair(Domain::Unix, proto, HOLDER)
}

#[test]
fn short_reads_cut_one_record_without_consuming_the_next() {
    let mut table = Socks::new();
    let (writer, reader) = pair(&mut table);
    assert_eq!(table.take(reader, 8, false).err().unwrap(), EAGAIN);
    assert_eq!(table.send_packet(writer, b"first"), Ok(5));
    assert_eq!(table.send_packet(writer, b"second"), Ok(6));
    let (bytes, len, _) = table.take(reader, 2, true).unwrap();
    assert_eq!((&bytes[..], len), (&b"fi"[..], 5));
    let (bytes, len, _) = table.take(reader, 2, false).unwrap();
    assert_eq!((&bytes[..], len), (&b"fi"[..], 5));
    let (bytes, len, _) = table.take(reader, 8, false).unwrap();
    assert_eq!((&bytes[..], len), (&b"second"[..], 6));
    assert_eq!(table.take(reader, 8, false).err().unwrap(), EAGAIN);
}

#[test]
fn release_reports_end_of_file_after_the_last_record() {
    let mut table = Socks::new();
    let (writer, reader) = pair(&mut table);
    assert_eq!(table.send_packet(writer, b"child"), Ok(5));
    table.release(writer, HOLDER);
    assert_ne!(table.bits(reader).unwrap() & 1, 0);
    assert_eq!(table.take(reader, 5, false).unwrap().0, b"child");
    assert!(table.take(reader, 5, false).unwrap().0.is_empty());
    assert_eq!(table.send_packet(reader, b"no peer"), Err(EPIPE));
}

/// A program started with the pair open: the parent keeps the reading end and
/// waits for the end of the other, which the new program had close-on-exec.
#[test]
fn an_exec_that_lets_its_end_go_is_heard_by_the_parent_that_waits() {
    const CHILD: u32 = 2;
    let mut table = Socks::new();
    let (writer, reader) = pair(&mut table);
    for end in [writer, reader] {
        table.get_mut(end).unwrap().holders.push(CHILD);
    }
    table.release(writer, HOLDER);
    assert_eq!(table.take(reader, 8, false).err().unwrap(), EAGAIN, "the child still holds it");
    for end in [writer, reader] {
        table.release(end, CHILD);
    }
    assert!(table.take(reader, 8, false).unwrap().0.is_empty(), "end of file");
    let clear = include_str!("../../../../../capsule_linux/src/linux/call/spawn/exec_clear.rs");
    let shed = &clear[clear.find("pub fn shed(").unwrap()..];
    assert!(shed.contains("f.cloexec && f.is_open()"));
    assert!(shed.contains("crate::linux::call::close(guest, fd)"), "sockets are let go too");
}

#[test]
fn backpressure_never_queues_a_partial_record() {
    let mut table = Socks::new();
    let (writer, reader) = pair(&mut table);
    table.get_mut(reader).unwrap().opts.rcvbuf = 600;
    assert_eq!(table.send_packet(writer, &[1; 25]), Err(EMSGSIZE));
    assert_eq!(table.send_packet(writer, &[2; 24]), Ok(24));
    assert_eq!(table.bits(writer).unwrap() & 4, 0);
    assert_eq!(table.send_packet(writer, b""), Err(EAGAIN));
    assert_eq!(table.take(reader, 24, false).unwrap().0, [2; 24]);
    assert_ne!(table.bits(writer).unwrap() & 4, 0);
}
