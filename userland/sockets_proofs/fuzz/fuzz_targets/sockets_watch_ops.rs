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

//! Any sequence of what clients and transports do to the watch table, from
//! any number of processes and threads: it never panics, never holds more
//! than its bounds, never has two doorbells out for one waiter, never hands
//! out a sequence number twice, and never hands over bits nobody asked for.

#![no_main]

use std::collections::HashSet;

use libfuzzer_sys::fuzz_target;
use sockets_proofs::sockets::SocketKey;
use sockets_proofs::watch::table::{Armed, Ready, Watches};

/// As net.sockets holds it: one watch per socket, and a waiter per watch.
const WATCH_CAP: usize = 256;
const WAITER_CAP: usize = WATCH_CAP;

fuzz_target!(|data: &[u8]| {
    let mut w = Box::new(Watches::<SocketKey, WATCH_CAP>::new());
    let mut seqs = HashSet::new();
    let mut out = [Ready { token: 0, bits: 0 }; 8];
    for op in data.chunks_exact(4) {
        let key = SocketKey { pid: u32::from(op[1] % 8), handle: u32::from(op[2] % 16) };
        let tid = 100 + u32::from(op[3] % 6);
        match op[0] % 7 {
            0 => {
                let _ = w.watch(key, op[3] >> 4, u64::from(op[2]), tid, op[1] >> 4);
            }
            1 => {
                w.unwatch(key);
            }
            2 => w.rearm(key, op[3] >> 6),
            3 => {
                if let Some(due) = w.observe(key, op[3] >> 4) {
                    assert_eq!(w.outstanding(due), None, "due while one is out");
                }
            }
            4 => {
                let before = w.outstanding(tid);
                if let Some((seq, n, _)) = w.harvest(tid, usize::from(op[1] % 9), &mut out) {
                    assert_eq!(before, None, "a second doorbell out");
                    assert!(n > 0 && seqs.insert(seq), "sequence number reused");
                    for r in &out[..n] {
                        assert!(r.bits != 0 && r.bits & !0x0F == 0);
                    }
                }
            }
            5 => {
                // The right seq, or (a client that lost its doorbell) any
                // other: either way nothing stays outstanding after.
                if let Some(seq) = w.outstanding(tid) {
                    let named = if op[1] & 1 == 0 { seq } else { 0 };
                    let want = if named == seq { Armed::Acked } else { Armed::Resent };
                    assert_eq!(w.arm(tid, named), want);
                    assert_eq!(w.outstanding(tid), None);
                    assert_eq!(w.arm(tid, seq), Armed::Resent, "an ARM twice owes nothing");
                }
                let (n, _) = w.take(tid, out.len(), &mut out);
                for r in &out[..n] {
                    assert!(r.bits != 0 && r.bits & !0x0F == 0);
                }
            }
            _ => {
                let pid = u32::from(op[1] % 8);
                w.forget(|k| k.pid == pid);
            }
        }
        assert!(w.watching() <= WATCH_CAP && w.waiters() <= WAITER_CAP);
        assert!(w.waiters() <= w.watching(), "a waiter outlived its watches");
    }
});
