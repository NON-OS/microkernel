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
//! Absorbed latent attention against the expanded heads: the attention
//! block of each layer of the tiny DeepSeek-V3, on the same input, adds
//! the same output to within f16 rounding, and the absorbed cache keeps
//! one latent key and value per position.

use super::deepseek3::{open, open_file};
use crate::tiny_ds3::split;
use tide_engine::forward::{attention_block, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Resident;
use tide_engine::pool::Serial;

/// What the attention block of `layer` adds to `h` over `n` positions.
fn added(m: &super::forward::Open, layer: usize, h: &[f32]) -> Vec<f32> {
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let rows: Vec<Row> = (0..h.len() / m.cfg.n_embd).map(|pos| Row { slot: 0, pos }).collect();
    let mut out = h.to_vec();
    attention_block(cx, layer, &rows, &mut out, &mut [KvCache::f16(&m.cfg)]).unwrap();
    out.iter().zip(h).map(|(a, b)| a - b).collect()
}

#[test]
fn absorbed_attention_matches_expanded() {
    let (whole, parts) = (open(), open_file(split(11)));
    assert!(!whole.cfg.absorbed && parts.cfg.absorbed);
    let h: Vec<f32> =
        (0..16 * whole.cfg.n_embd).map(|i| ((i * 29) % 31) as f32 / 15.0 - 1.0).collect();
    for layer in 0..whole.cfg.n_layer {
        let (a, b) = (added(&whole, layer, &h), added(&parts, layer, &h));
        let scale = a.iter().fold(0f32, |m, v| m.max(v.abs()));
        let worst = a.iter().zip(&b).fold(0f32, |m, (x, y)| m.max((x - y).abs()));
        eprintln!("layer {layer}: worst {worst} of {scale}");
        assert!(scale > 0.01 && worst < 5e-3 * scale, "layer {layer}: worst {worst} of {scale}");
    }
}

#[test]
fn absorbed_cache_keeps_the_latent() {
    let (whole, parts) = (open(), open_file(split(11)));
    let bytes = |m: &super::forward::Open| {
        let mut kv = KvCache::f16(&m.cfg);
        kv.write(
            0,
            0,
            &vec![0.0; m.cfg.cache().0 * m.cfg.cache().1],
            &vec![0.0; m.cfg.cache().0 * m.cfg.cache().2],
        );
        kv.bytes()
    };
    assert_eq!(parts.cfg.cache(), (1, 64 + 16, 64));
    assert_eq!((bytes(&whole), bytes(&parts)), (2 * 4 * (64 + 32), 2 * (80 + 64)));
}
