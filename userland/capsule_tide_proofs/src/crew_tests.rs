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
//! The crew on host threads, parked by spinning and yielding: every chunk
//! runs once and gives what one thread gives, round after round; a call
//! made from inside a job runs in place; and the engine sixteen-row tile
//! kernels fit the 64 KiB stacks NONOS gives each worker.

use crate::crew::{Crew, Park};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;
use tide_engine::kernels::{pack, TILE_ROWS};
use tide_engine::pool::Pool;
use tide_engine::quant::{Act, GgmlType};

/// The worker stack of NONOS (libc `WORKER_STACK`).
const STACK: usize = 64 * 1024;

struct Spin;

impl Park for Spin {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        while word.load(Ordering::Acquire) == expected {
            std::thread::yield_now();
        }
    }
    fn wake_all(&self, _: &AtomicU32) {}
}

fn crew(hands: u32) -> Arc<Crew<Spin>> {
    let c = Arc::new(Crew::new(Spin));
    for _ in 0..hands {
        let w = Arc::clone(&c);
        std::thread::Builder::new().stack_size(STACK).spawn(move || w.work()).unwrap();
        c.joined();
    }
    c
}

#[test]
fn every_chunk_once_round_after_round() {
    for hands in [0u32, 1, 3] {
        let c = crew(hands);
        for round in 0..200usize {
            let len = 1 + round * 37 % 1000;
            let mut data = vec![0f32; len];
            let calls = AtomicUsize::new(0);
            c.chunks(&mut data, 16, &|i, chunk| {
                calls.fetch_add(1, Ordering::Relaxed);
                chunk.iter_mut().enumerate().for_each(|(j, v)| *v = (i * 16 + j + round) as f32);
            });
            assert_eq!(calls.into_inner(), len.div_ceil(16));
            assert!(data.iter().enumerate().all(|(k, v)| *v == (k + round) as f32));
        }
        assert_eq!(c.hands(), hands);
    }
}

#[test]
fn a_job_inside_a_job_runs_in_place() {
    let c = crew(2);
    let mut outer = vec![0f32; 64];
    c.chunks(&mut outer, 8, &|i, chunk| {
        let mut inner = vec![0f32; 32];
        c.chunks(&mut inner, 4, &|j, part| part.fill((i * 100 + j) as f32));
        chunk.fill(inner.iter().sum());
    });
    let want = |i: usize| (0..8).map(|j| 4.0 * (i * 100 + j) as f32).sum::<f32>();
    assert!(outer.chunks(8).enumerate().all(|(i, ch)| ch.iter().all(|v| *v == want(i))));
}

#[test]
fn tile_kernels_fit_a_worker_stack() {
    // The bench best asks the host for AMX tiles or SME first, so the
    // tile kernels run where the CPU has them.
    let k = tide_bench::best();
    let n = 1024;
    for ty in [GgmlType::Q8_0, GgmlType::Q4K, GgmlType::Q6K] {
        let (per, bytes) = ty.block();
        let row_bytes = n / per * bytes;
        // Zero weights: any bytes are a valid block, and zero scales keep it finite.
        let w = vec![0u8; 4 * TILE_ROWS * row_bytes];
        let acts: Vec<Act> = (0..40).map(|a| Act::quantize(ty, &vec![a as f32; n])).collect();
        let (kind, rows) = Act::rows(&acts).unwrap();
        let packed = pack(&rows, n);
        let mut out = vec![1f32; 4 * TILE_ROWS * acts.len()];
        let c = crew(3);
        c.chunks(&mut out, TILE_ROWS * acts.len(), &|task, o| {
            let w = &w[task * TILE_ROWS * row_bytes..][..TILE_ROWS * row_bytes];
            k.rows16(kind, w, row_bytes, &rows, &packed, o);
        });
        assert!(out.iter().all(|v| *v == 0.0), "{ty:?} on {:?}", k.class);
    }
}
