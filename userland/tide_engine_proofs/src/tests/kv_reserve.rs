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
//! The cache of a request is asked of the heap before it starts: a cache
//! reserved for n positions takes all n, a second reservation of what it
//! holds succeeds, and a reservation the heap cannot hold is refused,
//! false, never an abort.

use super::forward::open;
use tide_engine::kv::KvCache;

#[test]
fn a_reserved_cache_takes_its_positions() {
    let m = open("qwen3");
    let mut kv = KvCache::f16(&m.cfg);
    let n = 40;
    assert!(kv.reserve(n));
    let (k, v) = (vec![0.5f32; m.cfg.kv_dim()], vec![0.25f32; m.cfg.kv_dim_v()]);
    for pos in 0..n {
        for layer in 0..m.cfg.n_layer {
            kv.write(layer, pos, &k, &v);
        }
    }
    let row = |w: usize| w * 2;
    assert_eq!(kv.bytes(), n * m.cfg.n_layer * (row(m.cfg.kv_dim()) + row(m.cfg.kv_dim_v())));
    assert!(kv.reserve(n), "reserving what is held again asks for nothing more");
}

#[test]
fn a_reservation_past_the_heap_is_refused_not_aborted() {
    let m = open("qwen3");
    let mut kv = KvCache::f16(&m.cfg);
    assert!(!kv.reserve(usize::MAX / 2));
    assert!(kv.reserve(8), "the cache is still usable");
}
