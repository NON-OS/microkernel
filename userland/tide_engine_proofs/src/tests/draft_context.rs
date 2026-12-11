// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A draft uses its own context limit while the target completes the request.

use crate::tests::engine::{ask, drain, spec, ID};
use crate::tests::forward::open;
use tide_engine::engine::{Engine, Resident, Runner, SessionSpec};
use tide_engine::forward::{Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, Resident as Whole};
use tide_engine::pool::Serial;
use tide_engine::tide::IoError;

struct BoundedDraft<'a> {
    inner: Resident<'a>,
    calls: usize,
}

impl Runner for BoundedDraft<'_> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kv: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        self.calls += 1;
        assert!(
            rows.iter().all(|row| row.pos < self.inner.cx.cfg.n_ctx),
            "draft ran beyond its context"
        );
        self.inner.run(rows, tokens, kv, logits_for)
    }

    fn bytes_streamed(&self) -> u64 {
        self.inner.bytes_streamed()
    }
}

#[test]
fn the_target_outlives_the_shorter_draft_context() {
    let model = open("qwen3");
    let store = Whole { file: &model.file };
    let target =
        Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &model.cfg, refs: &model.refs };
    let short = Config { n_ctx: 4, ..model.cfg };

    for (prompt, can_draft) in [(&[1, 2, 3][..], true), (&[1, 2, 3, 4, 5][..], false)] {
        let mut plain = Engine::new(model.cfg, ID);
        let id = plain.open_session(spec(7)).unwrap();
        let wanted = plain.submit(id, ask(prompt, 8)).unwrap();
        drain(&mut plain, &mut Resident::new(target), &[wanted]);

        let mut engine = Engine::new(model.cfg, ID);
        engine.attach_draft(short, [3; 32], true).unwrap();
        let session = engine.open_session(SessionSpec { draft_k: 4, ..spec(7) }).unwrap();
        let request = engine.submit(session, ask(prompt, 8)).unwrap();
        let mut draft =
            BoundedDraft { inner: Resident::new(Ctx { cfg: &short, ..target }), calls: 0 };
        for _ in 0..8 {
            if engine.receipt(request).is_ok() {
                break;
            }
            engine.step(&mut Resident::new(target), Some(&mut draft), 1).unwrap();
        }

        assert_eq!(draft.calls > 0, can_draft);
        assert_eq!(
            engine.receipt(request).unwrap().output_sha256,
            plain.receipt(wanted).unwrap().output_sha256
        );
    }
}
