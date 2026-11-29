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
//! Any sequence of WATCHes, level changes, sweeps, refused sends, ARMs,
//! UNWATCHes and ended owners against net.core's hop: it never panics,
//! every doorbell and ARM reply it writes reads back as one, carries only
//! defined bits for keys its waiter watches, a waiter never has two
//! doorbells out, and no seq is handed out twice.

#![no_main]

use std::collections::{HashMap, HashSet};

use libfuzzer_sys::fuzz_target;
use net_core_proofs::watch::doorbell::{ENTRY, HEADER};
use net_core_proofs::watch::doorbell_read::{decode_header, entry};
use net_core_proofs::watch::engine::Hop;
use net_core_proofs::watch::key::Watched;

const CAP: usize = 12;

fn key(b: u8) -> Watched {
    let owner = 300 + u32::from(b & 1);
    match (b >> 1) % 3 {
        0 => Watched::Conn { owner, index: u32::from(b >> 3) },
        1 => Watched::Listener { owner, index: u32::from(b >> 3) },
        _ => Watched::Udp { owner, port: u16::from(b >> 3) },
    }
}

fn check(msg: &[u8], watched: &HashMap<Watched, (u32, u64)>, tid: u32) -> u64 {
    let h = decode_header(msg).expect("a doorbell the reader accepts");
    for i in 0..h.count {
        let e = entry(msg, &h, i).expect("defined bits only");
        assert!(
            watched.values().any(|(t, tok)| *t == tid && *tok == e.token),
            "a token {tid} does not watch"
        );
    }
    h.seq
}

fuzz_target!(|data: &[u8]| {
    let mut hop = Hop::<CAP>::new();
    let mut level: HashMap<Watched, u8> = HashMap::new();
    let mut watched: HashMap<Watched, (u32, u64)> = HashMap::new();
    let mut out: HashMap<u32, u64> = HashMap::new();
    let mut seqs = HashSet::new();
    let mut buf = [0u8; HEADER + CAP * ENTRY];
    for op in data.chunks_exact(3) {
        let k = key(op[1]);
        let tid = k.owner();
        match op[0] % 7 {
            0 => {
                let token = u64::from(op[1]);
                let now = op[2] & 0x0F;
                if hop.watch(k, op[2] >> 4, token, tid, now).is_ok() {
                    level.insert(k, now);
                    // A replaced watch keeps its waiter's doorbell state.
                    watched.insert(k, (tid, token));
                }
            }
            1 | 2 => {
                level.insert(k, op[2] & 0x0F);
            }
            3 => {
                let refuse = op[2] & 1 == 1;
                let mut rung = Vec::new();
                hop.sweep(
                    |k| *level.get(&k).unwrap_or(&0),
                    4476,
                    &mut buf,
                    |t, msg| {
                        if refuse {
                            return false;
                        }
                        rung.push((t, msg.to_vec()));
                        true
                    },
                );
                for (t, msg) in rung {
                    let seq = check(&msg, &watched, t);
                    assert_ne!(seq, 0);
                    assert!(seqs.insert(seq), "seq handed out twice");
                    assert!(out.insert(t, seq).is_none(), "two doorbells out for {t}");
                }
            }
            4 => {
                let seq = out.remove(&tid).filter(|_| op[2] & 1 == 0).unwrap_or(0);
                let n = hop.arm(tid, seq, 4476, &mut buf);
                assert_eq!(check(&buf[..n], &watched, tid), 0);
                out.remove(&tid);
            }
            5 => {
                hop.unwatch(k);
                watched.remove(&k);
                if !watched.values().any(|(t, _)| *t == tid) {
                    out.remove(&tid);
                }
            }
            _ => {
                hop.forget(|x| x.owner() == tid);
                watched.retain(|x, _| x.owner() != tid);
                out.remove(&tid);
            }
        }
    }
});
