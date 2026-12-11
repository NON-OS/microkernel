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

//! Recording what a typing session puts on the wire (`tests::pace_signal`).

use crate::kit::run::Run;
use nsh_client::pace::{Pace, Pacer, LINGER_MS};
use nsh_server::Event as S;
use nsh_wire::LEN_BYTES;

/// One frame on the wire: which way, its length field, and when.
pub type Seen = (char, usize, u64);

/// The length fields of the whole frames in `bytes`.
fn lengths(bytes: &[u8]) -> Vec<usize> {
    let (mut at, mut out) = (0, Vec::new());
    while at + LEN_BYTES <= bytes.len() {
        let n = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        out.push(n);
        at += LEN_BYTES + n;
    }
    assert_eq!(at, bytes.len(), "whole frames");
    out
}

/// Type `keys` (each at its millisecond after the start), through the
/// pacer or, when `paced` is false, each key as it comes, and run until
/// `LINGER_MS` past the last key; every frame either side sends.
pub fn recorded(keys: &[(u64, &[u8])], paced: bool) -> Vec<Seen> {
    let mut run = Run::logged_in();
    let start = run.now;
    let (mut c_at, mut s_at, mut seen_events) = (run.c2s.len(), run.s2c.len(), run.s_events.len());
    let mut pacer = Pacer::new(start, 7);
    let mut jitter: u32 = 0x2545_f491;
    let end = keys.last().unwrap().0 + LINGER_MS + 50;
    let mut out = Vec::new();
    for t in 0..=end {
        run.now = start + t;
        for k in keys.iter().filter(|k| k.0 == t) {
            match paced {
                true => pacer.key(k.1, run.now),
                false => run.user(|c| c.input(k.1)).expect("input"),
            }
        }
        jitter = jitter.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        match pacer.due(run.now, jitter >> 8) {
            Some(Pace::Input(k)) => run.user(|c| c.input(&k)).expect("input"),
            Some(Pace::Keepalive) => run.user(|c| c.keepalive()).expect("keepalive"),
            None => {}
        }
        let echoes: Vec<Vec<u8>> = run.s_events[seen_events..]
            .iter()
            .filter_map(|e| if let S::Input(b) = e { Some(b.clone()) } else { None })
            .collect();
        seen_events = run.s_events.len();
        for e in echoes {
            run.host(|s, now, r| s.output(&e, now, r)).expect("echo");
        }
        run.host(|s, now, r| s.tick(now, r));
        run.pump();
        out.extend(lengths(&run.c2s[c_at..]).into_iter().map(|n| ('>', n, t)));
        out.extend(lengths(&run.s2c[s_at..]).into_iter().map(|n| ('<', n, t)));
        (c_at, s_at) = (run.c2s.len(), run.s2c.len());
    }
    assert!(run.c_err.is_none(), "{:?}", run.c_err);
    let shown: Vec<u8> = run
        .c_events
        .iter()
        .filter_map(|e| if let nsh_client::Event::Output(b) = e { Some(b.clone()) } else { None })
        .flatten()
        .collect();
    assert_eq!(shown, keys.iter().flat_map(|k| k.1.iter().copied()).collect::<Vec<_>>(), "echoed");
    out
}
