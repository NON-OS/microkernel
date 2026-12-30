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
//! The night job: the drafter learns from the answers of the target on this
//! machine. Each lesson is run through the drafter, and each answer token
//! is an example of a place it drafts (`train::example`); every fourth
//! lesson is held out. The adapter it has (or a new one, from `seed`) is
//! trained on the rest and kept only if it proposes the target token at
//! more held-out places than before; otherwise the drafter keeps what it
//! had. The same lessons and seed give the same adapter on any machine.

use super::head::{Head, CANDIDATES};
use super::lessons::Lesson;
use super::train::{accepted, example, train, Example};
use crate::forward::{forward, Ctx, Row};
use crate::kv::KvCache;
use alloc::vec::Vec;

/// The examples one night learns from, newest lessons first: what their
/// hidden states and candidates hold in memory (about 4 KiB each for a
/// 896-wide drafter) and the drafter passes it takes stay bounded: a
/// night blocks the service while it runs.
pub const EXAMPLES: usize = 4096;
const EPOCHS: usize = 8;
const RATE: f32 = 0.05;

/// What a night came to.
#[derive(Clone, Debug, PartialEq)]
pub struct Night {
    pub lessons: usize,
    pub learned: usize,
    pub held: usize,
    /// Held-out places proposed right, by the adapter before and after.
    pub before: usize,
    pub after: usize,
    /// The adapter to draft with from now on, if it did better.
    pub kept: Option<Head>,
    /// The memory the night held: its examples and the adapter it trained.
    pub bytes: u64,
}

/// The examples of one lesson on the drafter `cx`; none when the heap has
/// no room for its pass.
fn examples_of(cx: Ctx, lesson: &Lesson) -> Vec<Example> {
    let seq: Vec<u32> = lesson.context.iter().chain(&lesson.answer).copied().collect();
    let rows: Vec<Row> = (0..seq.len()).map(|pos| Row { slot: 0, pos }).collect();
    let Ok(h) = forward(cx, &rows, &seq, &mut [KvCache::f16(cx.cfg)]) else {
        return Vec::new();
    };
    let e = cx.cfg.n_embd;
    let first = lesson.context.len().max(1);
    (first..seq.len()).map(|t| example(cx, &h[(t - 1) * e..t * e], seq[t])).collect()
}

/// One night on the drafter `cx`, whose digest is `model_sha256`.
pub fn night(
    cx: Ctx,
    model_sha256: [u8; 32],
    now: Option<&Head>,
    lessons: &[Lesson],
    seed: u64,
) -> Night {
    let (mut learn, mut held) = (Vec::new(), Vec::new());
    for (i, lesson) in lessons.iter().enumerate().rev() {
        if learn.len() + held.len() >= EXAMPLES {
            break;
        }
        let into = if i % 4 == 3 { &mut held } else { &mut learn };
        into.extend(examples_of(cx, lesson));
    }
    let start = now
        .cloned()
        .unwrap_or_else(|| Head::new(model_sha256, cx.cfg.n_embd, cx.cfg.n_vocab, seed));
    let before = accepted(&start, &held);
    let mut trained = start;
    train(&mut trained, &learn, EPOCHS, RATE);
    let after = accepted(&trained, &held);
    let example = cx.cfg.n_embd * 4 + CANDIDATES * 8 + 16;
    let bytes =
        ((learn.len() + held.len()) * example + (trained.a.len() + trained.b.len()) * 4) as u64;
    Night {
        lessons: lessons.len(),
        learned: learn.len(),
        held: held.len(),
        before,
        after,
        kept: (after > before).then_some(trained),
        bytes,
    }
}
