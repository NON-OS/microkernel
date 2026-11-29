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
//! The hop against a real smoltcp connection: the levels are the ones
//! net.core's glue reads (poll_bits over the live socket), so what is rung
//! is what a stack moving bytes and a FIN would make the service ring.

use smoltcp::socket::tcp::Socket;
use smoltcp::time::Duration;

use super::doorbell::{ENTRY, HEADER};
use super::doorbell_read::{decode_header, entry};
use super::engine::Hop;
use super::key::Watched;
use super::table::{Ready, HUP, READ, WRITE};
use crate::tcp::pair::Pair;
use crate::tcp::poll_bits::poll_bits;

const CAP: usize = 4;
const SOCKETS: u32 = 300;
const KEY: Watched = Watched::Conn { owner: SOCKETS, index: 1 };

fn sweep(hop: &mut Hop<CAP>, p: &Pair) -> Vec<(u64, Vec<Ready>)> {
    let mut buf = [0u8; HEADER + CAP * ENTRY];
    let mut sent = Vec::new();
    let s = p.sockets.get::<Socket>(p.client);
    let level = poll_bits(s.state(), s.can_recv(), s.can_send());
    hop.sweep(
        |_| level,
        4476,
        &mut buf,
        |_, msg| {
            let h = decode_header(msg).unwrap();
            sent.push((h.seq, (0..h.count).map(|i| entry(msg, &h, i).unwrap()).collect()));
            true
        },
    );
    sent
}

fn arm(hop: &mut Hop<CAP>, seq: u64) {
    let mut buf = [0u8; HEADER + CAP * ENTRY];
    hop.arm(SOCKETS, seq, 4476, &mut buf);
}

#[test]
fn data_a_drain_more_data_and_a_fin_each_ring_once() {
    let mut p = Pair::established();
    let mut hop = Hop::<CAP>::new();
    let now = {
        let s = p.sockets.get::<Socket>(p.client);
        poll_bits(s.state(), s.can_recv(), s.can_send())
    };
    assert_eq!(now, WRITE, "established and empty");
    assert_eq!(hop.watch(KEY, READ | WRITE, 7, SOCKETS, now), Ok(WRITE));
    assert!(sweep(&mut hop, &p).is_empty(), "nothing new yet");

    // The peer sends: one READ.
    p.sockets.get_mut::<Socket>(p.server).send_slice(b"hello").unwrap();
    p.run(Duration::from_millis(500));
    let rung = sweep(&mut hop, &p);
    assert_eq!(rung.len(), 1);
    assert_eq!(rung[0].1, vec![Ready { token: 7, bits: READ }]);
    arm(&mut hop, rung[0].0);
    assert!(sweep(&mut hop, &p).is_empty(), "still readable is not news");

    // The client reads it all; the drain is seen; more data is news.
    let mut buf = [0u8; 64];
    let n = p.sockets.get_mut::<Socket>(p.client).recv_slice(&mut buf).unwrap();
    assert_eq!(&buf[..n], b"hello");
    assert!(sweep(&mut hop, &p).is_empty());
    p.sockets.get_mut::<Socket>(p.server).send_slice(b"again").unwrap();
    p.run(Duration::from_millis(500));
    let rung = sweep(&mut hop, &p);
    assert_eq!(rung.len(), 1);
    assert_eq!(rung[0].1, vec![Ready { token: 7, bits: READ }]);
    arm(&mut hop, rung[0].0);

    // The client drains, the peer closes: HUP, told once.
    p.sockets.get_mut::<Socket>(p.client).recv_slice(&mut buf).unwrap();
    assert!(sweep(&mut hop, &p).is_empty());
    p.sockets.get_mut::<Socket>(p.server).close();
    p.run(Duration::from_millis(500));
    let rung = sweep(&mut hop, &p);
    assert_eq!(rung.len(), 1);
    assert_eq!(rung[0].1.len(), 1);
    assert_ne!(rung[0].1[0].bits & HUP, 0, "the FIN is HUP: {:#x}", rung[0].1[0].bits);
    arm(&mut hop, rung[0].0);
    p.run(Duration::from_millis(500));
    assert!(sweep(&mut hop, &p).is_empty(), "HUP once");
}
