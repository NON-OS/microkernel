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

//! OP_CLOSE_CIRCUIT acts only on a circuit carrying the caller streams
//! those of and no one else: not an idle or just-built one, not the SOCKS front
//! (NKA-2026-125).

use crate::stream::{may_close, Stream, FRONT};

const OWNERS: [u32; 3] = [40, 41, FRONT];
const CIRCUITS: [u32; 2] = [8, 9];

fn opened_by(id: u16, circuit: u32, owner: u32) -> Stream {
    let mut s = Stream::new(id, circuit);
    s.owner = owner;
    s
}

/// Every table of up to three streams over two circuits and three owners.
#[test]
fn a_circuit_is_the_callers_to_close_exactly_when_every_stream_on_it_is_theirs() {
    let kinds: Vec<(u32, u32)> = CIRCUITS.iter().flat_map(|c| OWNERS.map(|o| (*c, o))).collect();
    let mut tables: Vec<Vec<(u32, u32)>> = vec![vec![]];
    for _ in 0..3 {
        let longer: Vec<_> = tables
            .iter()
            .filter(|t| t.len() == tables.last().map_or(0, |l| l.len()))
            .flat_map(|t| kinds.iter().map(move |k| [t.as_slice(), &[*k]].concat()))
            .collect();
        tables.extend(longer);
    }
    assert_eq!(tables.len(), 1 + 6 + 36 + 216);
    for table in &tables {
        let streams: Vec<Stream> =
            table.iter().enumerate().map(|(i, (c, o))| opened_by(i as u16 + 1, *c, *o)).collect();
        for caller in [40u32, 41] {
            for circuit in [7u32, 8, 9] {
                let on: Vec<u32> = table.iter().filter(|(c, _)| *c == circuit).map(|(_, o)| *o).collect();
                let want = !on.is_empty() && on.iter().all(|o| *o == caller);
                assert_eq!(may_close(&streams, caller, circuit), want, "{table:?} {caller} {circuit}");
            }
        }
    }
}

#[test]
fn an_idle_circuit_is_no_callers() {
    let streams = vec![opened_by(1, 9, 40)];
    assert!(!may_close(&streams, 40, 8));
    assert!(!may_close(&[], 40, 8));
}

#[test]
fn the_handler_asks_may_close_before_it_destroys() {
    let src = include_str!("../../../capsule_net_anon/src/server/handlers/close.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    assert!(at("!may_close(&state.streams, sender, id)") < at("destroy(id)"));
    assert!(!src.contains("carries_others"));
}
