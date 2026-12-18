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

//! The fork of a session cache timed in the booted guest (row TH-1), as
//! `tide-fork` times it on a host: a cache in the shape of coder-1.5b (28
//! layers, two KV heads of 128, f16) forked 200 times, each fork timed
//! alone on the clock page counter, with the bytes each side holds of its
//! own after the fork, which must be 0. The cache takes up to half of the
//! heap still free and at most the 32,768 positions of the host run, so
//! the heap peak of the class, printed before it, is not changed by it.

use crate::stats::note;
use alloc::format;
use tide_abi::KvBits;
use tide_engine::kv::{KvCache, KvFormat};

const POSITIONS: usize = 32_768;
const LAYERS: usize = 28;
const WIDTH: usize = 256;
const ROUNDS: usize = 200;

/// Times the forks and writes one `[TIDE-FORK]` line for `class`.
pub fn fork(class: &str) {
    let heap = nonos_libc::heap_stats();
    // A position holds a key and a value of WIDTH f16 in every layer.
    let per_position = LAYERS * WIDTH * 2 * 2;
    let free = heap.size.saturating_sub(heap.used) / 2;
    let positions = (free / per_position).min(POSITIONS);
    if positions == 0 {
        note(format!("[TIDE-FORK] class {class}: no room for a cache\n").as_bytes());
        return;
    }
    let format = KvFormat { bits: KvBits::F16, width: WIDTH, key_width: WIDTH };
    let mut kv = KvCache::new(format, LAYERS);
    let row = [0.5f32; WIDTH];
    for p in 0..positions {
        for layer in 0..LAYERS {
            kv.write(layer, p, &row, &row);
        }
    }
    let mib = kv.bytes() >> 20;
    let (mut best, mut worst, mut copied) = (u64::MAX, 0u64, 0usize);
    for _ in 0..ROUNDS {
        let before = nonos_libc::time::counter_now();
        let (next, child) = kv.fork();
        let after = nonos_libc::time::counter_now();
        let ns = before.zip(after).and_then(|(b, a)| {
            nonos_libc::time::counter_ns(a)?.checked_sub(nonos_libc::time::counter_ns(b)?)
        });
        let Some(ns) = ns else {
            note(format!("[TIDE-FORK] class {class}: no clock page counter\n").as_bytes());
            return;
        };
        (best, worst) = (best.min(ns), worst.max(ns));
        copied = copied.max(next.bytes().saturating_add(child.bytes()));
        kv = next;
    }
    note(
        format!(
            "[TIDE-FORK] class {class}: {positions} positions, {mib} MiB of KV; best {}.{:02} us, worst {}.{:02} us over {ROUNDS}; bytes copied {copied}\n",
            best / 1000,
            best % 1000 / 10,
            worst / 1000,
            worst % 1000 / 10
        )
        .as_bytes(),
    );
}
