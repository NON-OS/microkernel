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
//! A forked KV cache: both sides read every position the parent held, each
//! writes after the fork point without the other seeing it, and nothing the
//! parent held is copied.

use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Config;

fn config() -> Config {
    let file = crate::tiny::model("qwen3", 1);
    Config::read(&Gguf::parse(&file).unwrap()).unwrap()
}

fn row(width: usize, p: usize) -> Vec<f32> {
    (0..width).map(|i| (p * 1000 + i) as f32 * 0.01).collect()
}

fn filled(cfg: &Config, n: usize) -> KvCache {
    let mut kv = KvCache::f16(cfg);
    for p in 0..n {
        for layer in 0..cfg.n_layer {
            kv.write(layer, p, &row(cfg.kv_dim(), p), &row(cfg.kv_dim(), p + 50));
        }
    }
    kv
}

fn key(cfg: &Config, kv: &KvCache, layer: usize, pos: usize) -> Vec<f32> {
    let mut k = vec![0f32; cfg.head_dim];
    kv.key(&SCALAR, layer, pos, 0, &mut k);
    k
}

#[test]
fn both_sides_read_the_parent_and_hold_nothing_of_it() {
    let cfg = config();
    let parent = filled(&cfg, 6);
    let want: Vec<Vec<f32>> = (0..6).map(|p| key(&cfg, &parent, 1, p)).collect();
    let (left, right) = parent.fork();
    for side in [&left, &right] {
        assert_eq!((side.len(), side.bytes()), (6, 0), "no position copied");
        for (p, w) in want.iter().enumerate() {
            assert_eq!(&key(&cfg, side, 1, p), w);
        }
    }
}

#[test]
fn a_write_after_the_fork_is_seen_by_its_side_alone() {
    let cfg = config();
    let (mut left, mut right) = filled(&cfg, 4).fork();
    let w = cfg.kv_dim();
    for layer in 0..cfg.n_layer {
        left.write(layer, 4, &row(w, 70), &row(w, 71));
        right.write(layer, 4, &row(w, 90), &row(w, 91));
    }
    assert_ne!(key(&cfg, &left, 0, 4), key(&cfg, &right, 0, 4));
    assert_eq!(key(&cfg, &left, 0, 3), key(&cfg, &right, 0, 3));
    assert_eq!(left.bytes(), right.bytes());
    assert_eq!(left.bytes(), w * 2 * 2 * cfg.n_layer, "one position each, its own");
}

#[test]
fn forks_of_forks_read_through_every_level() {
    let cfg = config();
    let mut kv = filled(&cfg, 2);
    let w = cfg.kv_dim();
    for depth in 0..8 {
        let (next, _child) = kv.fork();
        kv = next;
        for layer in 0..cfg.n_layer {
            kv.write(layer, 2 + depth, &row(w, 2 + depth), &row(w, 52 + depth));
        }
    }
    let flat = filled(&cfg, 10);
    for p in 0..10 {
        assert_eq!(key(&cfg, &kv, 0, p), key(&cfg, &flat, 0, p), "position {p}");
    }
}

#[test]
#[should_panic(expected = "never cut into its shared prefix")]
fn a_side_is_never_cut_below_the_fork_point() {
    let cfg = config();
    let (mut left, _right) = filled(&cfg, 3).fork();
    left.truncate(2);
}
