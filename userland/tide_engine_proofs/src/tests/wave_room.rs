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
//! The working memory of a wave: bounded from the dimensions of the model
//! (`wave_bytes`), the logits of a wave held to WAVE_LOGITS rows, and the
//! room held from the open of the model on, refused with its sizes when
//! the heap has none.

use super::engine::{ask, spec, ID};
use super::forward::open;
use tide_abi::EndState;
use tide_bench::{measuring, refusing};
use tide_engine::engine::{wave_bytes, Engine, Resident, Runner, SessionSpec, WaveRoom};
use tide_engine::engine::{WAVE_LOGITS, WAVE_ROWS};
use tide_engine::forward::{logits, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_engine::tide::IoError;

const ARCHS: [&str; 5] = ["qwen3", "qwen2", "llama", "qwen3moe", "deepseek2"];

/// What a wave asks of the heap stays within `wave_bytes` of its rows and
/// logits, besides the keys and values its rows meet: a prompt written in
/// a wave of many rows, and a wave of many sessions each giving logits.
#[test]
fn the_working_memory_of_a_wave_is_within_what_the_model_holds_for_it() {
    for arch in ARCHS {
        let m = open(arch);
        let store = Whole { file: &m.file };
        let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
        let (kv_heads, hd, hv) = m.cfg.cache();
        for rows in [16, 64, 100] {
            let mut e = Engine::new(m.cfg, ID);
            let s = e.open_session(spec(31)).unwrap();
            let prompt: Vec<u32> = (0..rows as u32).map(|t| t % 60 + 2).collect();
            e.submit(s, ask(&prompt, 2)).unwrap();
            let (_, most) = measuring(|| e.step(&mut Resident::new(cx), None, 4).unwrap());
            let met = (kv_heads * rows * (hd + hv) * 4) as u64;
            assert!(most <= wave_bytes(&m.cfg, rows, 1) + met, "{arch}: {rows} rows took {most}");
        }
        // The head alone: every row of a wave giving logits.
        for rows in [1, 16, 64] {
            let h = vec![0.5f32; rows * m.cfg.n_embd];
            let (_, most) = measuring(|| logits(cx, &h));
            assert!(most <= wave_bytes(&m.cfg, 0, rows), "{arch}: {rows} logits took {most}");
        }
        let mut e = Engine::new(m.cfg, ID);
        let sessions = 40;
        for _ in 0..sessions {
            let s = e.open_session(spec(31)).unwrap();
            e.submit(s, ask(&[5, 6], 3)).unwrap();
        }
        e.step(&mut Resident::new(cx), None, sessions).unwrap();
        let (_, most) = measuring(|| e.step(&mut Resident::new(cx), None, sessions).unwrap());
        let met = (4 * (hd + hv) * 4) as u64;
        let bound = wave_bytes(&m.cfg, sessions, sessions) + met;
        assert!(most <= bound, "{arch}: {sessions} sessions took {most}");
    }
}

/// The model runner of a test, keeping the most rows of logits a wave
/// asked of it.
struct Counted<'a> {
    inner: Resident<'a>,
    most: usize,
}

impl Runner for Counted<'_> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kv: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        self.most = self.most.max(logits_for.len());
        self.inner.run(rows, tokens, kv, logits_for)
    }

    fn bytes_streamed(&self) -> u64 {
        self.inner.bytes_streamed()
    }
}

/// A wave asks at most WAVE_LOGITS rows of logits: of many sessions only
/// so many ride, of many drafts only so many tokens are checked; the rest
/// wait for the next wave, and every request ends as it would have.
#[test]
fn a_wave_gives_at_most_wave_logits_rows_of_logits() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    for (sessions, draft_k) in [(WAVE_LOGITS + 16, 0), (30, 4)] {
        let mut e = Engine::new(m.cfg, ID);
        e.attach_draft(m.cfg, [3; 32], true).unwrap();
        let requests: Vec<u64> = (0..sessions)
            .map(|_| {
                let s = e.open_session(SessionSpec { draft_k, ..spec(31) }).unwrap();
                e.submit(s, ask(&[5, 6], 6)).unwrap()
            })
            .collect();
        let mut model = Counted { inner: Resident::new(cx), most: 0 };
        while e.step(&mut model, Some(&mut Resident::new(cx)), sessions).unwrap() > 0 {}
        assert!(model.most <= WAVE_LOGITS, "a wave asked {} rows of logits", model.most);
        assert!(model.most > WAVE_LOGITS / 2, "the waves were full: {}", model.most);
        for r in requests {
            assert_eq!(e.receipt(r).unwrap().end_state, EndState::Length);
        }
    }
}

/// The room of a wave is held when the model opens and kept across the
/// waves; a heap with no room for it refuses the open with the sizes.
#[test]
fn an_open_whose_wave_the_heap_cannot_hold_is_refused_with_its_sizes() {
    let m = open("qwen3");
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut e = Engine::new(m.cfg, ID);
    let want = WaveRoom {
        bytes: wave_bytes(&m.cfg, WAVE_ROWS, WAVE_LOGITS),
        rows: WAVE_ROWS,
        logits: WAVE_LOGITS,
    };
    assert_eq!(e.wave_room(), want);
    assert_eq!(refusing(want.bytes as usize - 1, || e.hold_wave()), Err(want));
    assert_eq!(e.wave_held(), 0, "nothing held of a refused open");
    e.hold_wave().unwrap();
    assert!(e.wave_held() as u64 >= want.bytes);
    let s = e.open_session(spec(31)).unwrap();
    e.submit(s, ask(&[5, 6, 7], 4)).unwrap();
    // A wave works in the room held for it: given back while it runs, its
    // blocks fit where the room was, and the heap holds no more than before.
    let (_, unheld) = measuring(|| {
        let mut bare = Engine::new(m.cfg, ID);
        let s = bare.open_session(spec(31)).unwrap();
        bare.submit(s, ask(&[5, 6, 7], 4)).unwrap();
        bare.step(&mut Resident::new(cx), None, 4).unwrap()
    });
    let (_, held) = measuring(|| e.step(&mut Resident::new(cx), None, 4).unwrap());
    assert!(held < unheld / 4, "a wave beside its room took {held}, alone {unheld}");
    while e.step(&mut Resident::new(cx), None, 4).unwrap() > 0 {}
    assert!(e.wave_held() as u64 >= want.bytes, "held again after each wave");
}
