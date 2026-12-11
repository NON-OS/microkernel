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

//! How fast a loopback stream moves bytes through net.sockets' own queues
//! (loopback/stream.rs), on the host: the in-service part of a loopback
//! send and read, with no IPC or kernel cost. Run on demand:
//! `cargo test --release loopback_rate -- --ignored --nocapture`.

use std::time::Instant;

use nonos_libc::serial;

use crate::fresh_table::fresh;
use crate::loopback::listen::{accept, connect};
use crate::loopback::stream::{recv, send, Owed};
use crate::loopback_stream_tests::listener;
use crate::protocol::E_OK;
use crate::sockets::{Kind, SOCKETS};

#[test]
#[ignore]
fn loopback_rate() {
    let _t = fresh();
    let _s = serial();
    let l = listener(300, 6900);
    let c = SOCKETS.open(301, Kind::Stream).unwrap();
    connect(c, 6900).unwrap();
    let s = accept(l).unwrap();
    let owed = Owed { ipc: 0, op: 7, request_id: 0 };
    for chunk in [1500usize, 16 * 1024, 64 * 1024] {
        let total: usize = 512 << 20;
        let (data, mut out) = (vec![7u8; chunk], vec![0u8; chunk]);
        let start = Instant::now();
        let mut moved = 0;
        while moved < total {
            assert_eq!(send(c, &data, owed), Some(E_OK));
            moved += recv(s, &mut out).unwrap();
        }
        let secs = start.elapsed().as_secs_f64();
        println!("loopback {chunk} B sends: {:.0} MiB/s", (moved >> 20) as f64 / secs);
    }
}
