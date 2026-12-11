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
//! Copy drafts: a session given spans of granted files proposes the tokens
//! that follow where the end of its context occurs in them, and the wave keeps
//! only those it would make itself. The output is the same with or without
//! sources, greedy or sampled; a source that holds the answer saves waves;
//! the refusals are those of the ABI.

use super::engine::{ask, spec, ID};
use super::forward::open;
use tide_abi::{errno, SOURCE_TOKENS_MAX};
use tide_engine::engine::{Engine, Resident, Submission};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;

const PROMPT: [u32; 6] = [3, 14, 15, 9, 26, 5];

fn greedy(input: &[u32], n: u32) -> Submission<'_> {
    Submission { temperature_16: 0, top_k: 1, ..ask(input, n) }
}

/// (tokens, waves, drafted tokens kept) of one request on a fresh engine,
/// so no answer is remembered from another run.
fn run(source: &[&[u32]], s: Submission, cap: usize) -> (Vec<u32>, u64, u64) {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut r = Resident::new(cx);
    let mut e = Engine::new(m.cfg, ID);
    e.set_rows_per_wave(cap);
    let id = e.open_session(spec(7)).unwrap();
    source.iter().for_each(|span| e.put_source(id, span).unwrap());
    let req = e.submit(id, s).unwrap();
    for _ in 0..100 {
        if e.receipt(req).is_ok() {
            break;
        }
        e.step(&mut r, None, 1).unwrap();
        let wave = e.take_wave().unwrap();
        assert!(wave.rows as usize <= cap, "{} rows in a {cap}-row wave", wave.rows);
    }
    assert!(e.receipt(req).is_ok(), "request finished");
    let st = e.status(0);
    (e.poll(id, 1000).unwrap().0, st.waves, st.drafted_accepted)
}

#[test]
fn copies_save_waves_and_change_no_token() {
    for sampled in [false, true] {
        let asked = || if sampled { ask(&PROMPT, 40) } else { greedy(&PROMPT, 40) };
        let (alone, waves, kept) = run(&[], asked(), usize::MAX);
        assert_eq!((alone.len(), kept), (40, 0));
        // The granted file holds the answer after the prompt: one wave
        // makes the first token, then most of the rest are copied.
        let file: Vec<u32> = [&[8, 8][..], &PROMPT, &alone, &[1, 2]].concat();
        let (copied, fewer, kept) = run(&[&[60, 61, 62], &file], asked(), usize::MAX);
        assert_eq!(copied, alone, "the same tokens");
        for cap in [1, 4, 10] {
            assert_eq!(run(&[&file], asked(), cap).0, alone);
        }
        assert!(kept >= 30 && fewer <= waves / 4, "kept {kept}, {fewer} waves of {waves}");
        // A file that is not the answer changes nothing either.
        let other: Vec<u32> = (0..300).map(|i| (i * 7 + 3) % 64).collect();
        assert_eq!(run(&[&other], asked(), usize::MAX).0, alone);
    }
}

#[test]
fn spans_are_refused_as_the_abi_says() {
    let m = open("qwen3");
    let mut e = Engine::new(m.cfg, ID);
    let s = e.open_session(spec(1)).unwrap();
    assert_eq!(e.put_source(s, &[]), Err(errno::EINVAL));
    assert_eq!(e.put_source(s, &[1, 64]), Err(errno::EINVAL), "past the vocabulary");
    assert_eq!(e.put_source(99, &[1, 2, 3]), Err(errno::ENOENT));
    let big = vec![5u32; SOURCE_TOKENS_MAX / 2];
    assert_eq!((e.put_source(s, &big), e.put_source(s, &big)), (Ok(()), Ok(())));
    assert_eq!(e.put_source(s, &[1]), Err(errno::E2BIG));
}
