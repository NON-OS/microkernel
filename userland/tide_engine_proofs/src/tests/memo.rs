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
//! Exact memoisation: a deterministic request with a finished request
//! receipt inputs is answered from its tokens with no wave, the same
//! receipt byte for byte, a record that replays, and a context the next
//! request continues exactly as after a run. Anything else is computed.

use super::engine::{ask, drain, spec, ID};
use super::forward::open;
use tide_abi::Mode;
use tide_engine::engine::{replay, Engine, Resident, SessionSpec, Verdict};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

#[test]
fn the_same_inputs_are_answered_without_a_wave() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = || Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(cx());
    let mut e = Engine::new(m.cfg, ID);
    let (a, b) = (e.open_session(spec(4)).unwrap(), e.open_session(spec(4)).unwrap());
    let ra = e.submit(a, ask(&[1, 2, 3, 4], 8)).unwrap();
    let computed = drain(&mut e, &mut run, &[ra]).remove(0);
    let waves = e.status(0).waves;
    let rb = e.submit(b, ask(&[1, 2, 3, 4], 8)).unwrap();
    let answered = drain(&mut e, &mut run, &[rb]).remove(0);
    assert_eq!(e.status(0).waves, waves, "no wave ran");
    assert_eq!(answered.sealed(), computed.sealed(), "the same receipt, byte for byte");
    let (ta, tb) = (e.poll(a, 100).unwrap().0, e.poll(b, 100).unwrap().0);
    assert_eq!((ta.len(), &ta), (8, &tb), "the same tokens, handed out the same way");
    assert_eq!(e.memo_counts(), (2, 1));
    // Its record replays: the answer is the one a run gives.
    let (head, context, output) = e.record(rb).unwrap();
    let checked = replay(&mut Resident::new(cx()), m.cfg, &head, &context, &output);
    assert_eq!(checked, Ok(Verdict::Match));
    // Both sessions go on alike: the answer of b joined its context uncached.
    let (na, nb) = (e.submit(a, ask(&[9, 8], 6)).unwrap(), e.submit(b, ask(&[9, 8], 6)).unwrap());
    let next = drain(&mut e, &mut run, &[na, nb]);
    assert_eq!(next[0].output_sha256, next[1].output_sha256);
    assert_eq!(next[0].input_sha256, next[1].input_sha256);
}

#[test]
fn other_inputs_and_other_modes_are_computed() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(cx);
    let mut e = Engine::new(m.cfg, ID);
    let first = e.open_session(spec(4)).unwrap();
    let r = e.submit(first, ask(&[1, 2, 3, 4], 8)).unwrap();
    drain(&mut e, &mut run, &[r]);
    let asks =
        [(spec(5), 8, &[1u32, 2, 3, 4][..]), (spec(4), 7, &[1, 2, 3, 4]), (spec(4), 8, &[1, 2, 3])];
    for (s, n, input) in asks {
        let id = e.open_session(s).unwrap();
        let waves = e.status(0).waves;
        let r = e.submit(id, ask(input, n)).unwrap();
        drain(&mut e, &mut run, &[r]);
        assert!(e.status(0).waves > waves, "seed, budget or input differ: computed");
    }
    assert_eq!(e.memo_counts(), (4, 0));
    let fast = e.open_session(SessionSpec { mode: Mode::Fast, ..spec(4) }).unwrap();
    let r = e.submit(fast, ask(&[1, 2, 3, 4], 8)).unwrap();
    drain(&mut e, &mut run, &[r]);
    assert_eq!(e.memo_counts(), (4, 0), "only deterministic requests are asked");
}
