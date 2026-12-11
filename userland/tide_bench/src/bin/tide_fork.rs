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
//! The time to fork the KV cache of a session (`KvCache::fork`, row TH-1): a cache
//! of POSITIONS positions in the shape of coder-1.5b (28 layers, two KV heads
//! of 128, f16), forked ROUNDS times, each fork timed alone, with the bytes
//! each side holds of its own after the fork, which must be 0.
//!
//!     cargo run --release --manifest-path userland/tide_bench/Cargo.toml \
//!       --bin tide-fork

use std::time::Instant;
use tide_abi::KvBits;
use tide_engine::kv::{KvCache, KvFormat};

const POSITIONS: usize = 32_768;
const LAYERS: usize = 28;
const WIDTH: usize = 256;
const ROUNDS: usize = 200;

fn main() {
    let format = KvFormat { bits: KvBits::F16, width: WIDTH, key_width: WIDTH };
    let mut kv = KvCache::new(format, LAYERS);
    let row = vec![0.5f32; WIDTH];
    for p in 0..POSITIONS {
        for layer in 0..LAYERS {
            kv.write(layer, p, &row, &row);
        }
    }
    println!("tide-fork: {} positions, {} MiB of KV", kv.len(), kv.bytes() >> 20);
    let (mut best, mut worst, mut copied) = (f64::INFINITY, 0f64, 0usize);
    for _ in 0..ROUNDS {
        let start = Instant::now();
        let (next, child) = kv.fork();
        let took = start.elapsed().as_secs_f64();
        (best, worst) = (best.min(took), worst.max(took));
        copied = copied.max(next.bytes() + child.bytes());
        kv = next;
    }
    println!(
        "fork: best {:.2} us, worst {:.2} us over {ROUNDS}; bytes copied {copied}",
        best * 1e6,
        worst * 1e6
    );
}
