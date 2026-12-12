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
//! A machine measures itself for a split: one layer of a pass timed as the
//! fewest of its tries, the bytes of each layer and of its cache, and the
//! layers its memory holds. Two machines so measured split the model as
//! their speed and room say.

use super::forward::{open, Open};
use tide_abi::KvBits;
use tide_engine::engine::{cache_bytes, layer_bytes, layer_ns, room};
use tide_engine::forward::Ctx;
use tide_engine::kernels::SCALAR;
use tide_engine::model::{Ffn, Resident as Whole};
use tide_engine::pool::Serial;
use tide_mesh::{split, Machine};

/// A clock that reads each of `times` in turn.
fn clock(times: Vec<u64>) -> impl FnMut() -> u64 {
    let mut at = times.into_iter();
    move || at.next().unwrap_or(u64::MAX)
}

/// One layer of `m`, timed against `times`.
fn timed(m: &Open, tries: usize, times: Vec<u64>) -> u64 {
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    layer_ns(cx, tries, &mut clock(times))
}

#[test]
fn a_layer_takes_the_fewest_of_the_passes_over_the_layers() {
    let m = open("qwen3");
    let l = m.cfg.n_layer as u64;
    let times = vec![0, 900 * l, 1000 * l, 1300 * l, 2000 * l, 2700 * l];
    assert_eq!(timed(&m, 3, times.clone()), 300, "900, 300 and 700 a layer: the fewest");
    assert_eq!(timed(&m, 1, times.clone()), 900, "one try is the one pass");
    assert_eq!(timed(&m, 0, times), 900, "no tries is one");
    let mut real = {
        let t = std::time::Instant::now();
        move || t.elapsed().as_nanos() as u64
    };
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    assert!(layer_ns(cx, 2, &mut real) < 1_000_000_000, "the test model passes in under a second");
}

#[test]
fn the_room_of_a_machine_counts_the_largest_layer_and_its_cache() {
    let m = open("qwen3");
    let layers = m.refs.layers.len();
    let each: Vec<u64> = m.refs.layers.iter().map(layer_bytes).collect();
    let core: u64 = m.refs.layers[0].core().iter().map(|t| t.bytes).sum();
    assert_eq!(each[0], core, "a dense layer is its tensors");
    let (heads, key, value) = m.cfg.cache();
    let cache = cache_bytes(&m.cfg, KvBits::F16, 64).unwrap();
    assert_eq!(cache, (2 * heads * (key + value) * 64) as u64, "f16 keys and values a token");
    let one = each.iter().max().unwrap() + cache;
    assert_eq!(room(&m.refs, 2 * one, cache), 2.min(layers));
    assert_eq!(room(&m.refs, 2 * one - 1, cache), 1.min(layers));
    assert_eq!(room(&m.refs, u64::MAX, cache), layers, "never more than the model has");
    assert_eq!(room(&m.refs, one - 1, cache), 0);
    let mut uneven = m.refs.clone();
    uneven.layers[1].o.bytes += 4096;
    assert_eq!(room(&uneven, 2 * one + 4096, cache), 1, "counted at the largest layer");
    let moe = open("qwen3moe");
    let layer = &moe.refs.layers[0];
    let core: u64 = layer.core().iter().map(|t| t.bytes).sum();
    let Ffn::Moe { gate, up, down, .. } = &layer.ffn else { panic!("a mixture of experts") };
    assert_eq!(layer_bytes(layer), core + gate.bytes + up.bytes + down.bytes, "experts held too");
}

#[test]
fn two_measured_machines_split_the_model_as_their_speed_and_room_say() {
    let m = open("qwen3");
    let (layers, l) = (m.refs.layers.len(), m.cfg.n_layer as u64);
    assert!(layers >= 2);
    let cache = cache_bytes(&m.cfg, KvBits::F16, 64).unwrap();
    let one = m.refs.layers.iter().map(layer_bytes).max().unwrap() + cache;
    let fast =
        Machine { layer_ns: timed(&m, 1, vec![0, 100 * l]), room: room(&m.refs, one, cache) };
    let slow =
        Machine { layer_ns: timed(&m, 1, vec![0, 300 * l]), room: room(&m.refs, u64::MAX, cache) };
    assert_eq!((fast.layer_ns, fast.room), (100, 1));
    assert_eq!(split(layers, &fast, &slow), Some(1), "the fast machine takes all it holds");
    let roomy = Machine { room: layers, ..fast };
    assert_eq!(split(layers, &roomy, &slow), Some(layers), "and the whole model when it fits");
    let small = Machine { room: 0, ..slow };
    assert_eq!(split(layers, &fast, &small), None, "a model the two cannot hold has no split");
}
