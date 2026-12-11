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

//! A thousand agents on one project prefix (row TH-2): each session opened
//! on the one kept prefix answers as its whole prompt does alone, token
//! for token, and the positions of the prefix are held once for all of
//! them, not once for each.

use super::engine::{ask, drain, spec, ID};
use super::forward::open;
use tide_abi::KvBits;
use tide_engine::engine::{Engine, Resident, SessionSpec};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

const PROJECT: [u32; 24] = [
    11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34,
];
const AGENTS: usize = 1000;

fn on(prefix: [u8; 32], bits: KvBits) -> SessionSpec {
    SessionSpec { prefix, kv_bits: bits, ..spec(8) }
}

/// The task of agent `i`: two tokens no other agent has, within the 64
/// of the test model.
fn task(i: usize) -> [u32; 2] {
    [32 + (i % 32) as u32, 32 + (i / 32) as u32]
}

#[test]
fn a_thousand_agents_share_one_prefix_and_answer_as_alone() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let ctx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(ctx);
    let bits = KvBits::Q8;
    let alone: Vec<_> = (0..AGENTS)
        .map(|i| {
            let mut e = Engine::new(m.cfg, ID);
            let s = e.open_session(on([0; 32], bits)).unwrap();
            let whole: Vec<u32> = PROJECT.iter().chain(&task(i)).copied().collect();
            let asked = e.submit(s, ask(&whole, 3)).unwrap();
            let r = drain(&mut e, &mut run, &[asked]);
            (r[0].output_sha256, r[0].input_sha256, e.status(0).kv_bytes)
        })
        .collect();
    let mut e = Engine::new(m.cfg, ID);
    let (id, project) = e.put_prefix(&mut run, &PROJECT, bits).unwrap();
    let tasks: Vec<[u32; 2]> = (0..AGENTS).map(task).collect();
    let sessions: Vec<u64> = (0..AGENTS).map(|_| e.open_session(on(id, bits)).unwrap()).collect();
    let asked: Vec<u64> =
        sessions.iter().zip(&tasks).map(|(s, t)| e.submit(*s, ask(t, 3)).unwrap()).collect();
    let shared = drain(&mut e, &mut run, &asked);
    for (i, (r, a)) in shared.iter().zip(&alone).enumerate() {
        assert_eq!((r.output_sha256, r.input_sha256, r.prefix), (a.0, a.1, id), "agent {i}");
    }
    let own = alone[0].2 - project;
    assert!(own > 0 && own < project / 4, "an agent holds its task, not the project");
    assert_eq!(e.status(0).kv_bytes, project + AGENTS as u64 * own, "the project held once");
}
