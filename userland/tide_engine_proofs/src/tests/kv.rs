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
//! The KV cache keeps what each position wrote, in f16, and forgets drafted
//! positions on truncation.

use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Config;
use tide_engine::quant::{f16_to_f32, f32_to_f16};

#[test]
fn positions_round_trip_and_truncate() {
    let file = crate::tiny::model("qwen3", 1);
    let cfg = Config::read(&Gguf::parse(&file).unwrap()).unwrap();
    let mut kv = KvCache::f16(&cfg);
    let width = cfg.kv_dim();
    let row = |p: usize| -> Vec<f32> { (0..width).map(|i| (p * 1000 + i) as f32 * 0.01).collect() };
    for p in 0..5 {
        for layer in 0..cfg.n_layer {
            kv.write(layer, p, &row(p), &row(p + 50));
        }
    }
    assert_eq!((kv.len(), kv.bytes()), (5, 5 * width * 2 * 2 * cfg.n_layer));
    let mut k = vec![0f32; cfg.head_dim];
    kv.key(&SCALAR, 1, 3, 1, &mut k);
    let want: Vec<f32> =
        row(3)[cfg.head_dim..].iter().map(|v| f16_to_f32(f32_to_f16(*v))).collect();
    assert_eq!(k, want);
    kv.truncate(2);
    assert_eq!(kv.len(), 2);
    kv.write(0, 2, &row(9), &row(9));
    assert_eq!(kv.len(), 2, "a position counts once every layer holds it");
}

#[test]
#[should_panic(expected = "past the cache's end")]
fn a_gap_is_refused() {
    let file = crate::tiny::model("qwen3", 1);
    let cfg = Config::read(&Gguf::parse(&file).unwrap()).unwrap();
    let mut kv = KvCache::f16(&cfg);
    kv.write(0, 1, &vec![0.0; cfg.kv_dim()], &vec![0.0; cfg.kv_dim()]);
}
