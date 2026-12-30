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
//! A cache whose keys are wider than its values, as DeepSeek-V2 heads
//! are (192 against 128): each head key and value read back at their
//! own widths, at every width of cache, and an image of it wakes as it was.

use crate::rng::Rng;
use tide_abi::KvBits;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::{KvCache, KvFormat};

const HEADS: usize = 4;
const KH: usize = 192;
const VH: usize = 128;

#[test]
fn keys_wider_than_values() {
    let mut r = Rng(17);
    assert!(
        KvFormat::split(KvBits::Q8, (HEADS * 48, 48), (HEADS * VH, VH)).is_none(),
        "keys not whole blocks"
    );
    for bits in [KvBits::F16, KvBits::Q8, KvBits::Q4] {
        let f = KvFormat::split(bits, (HEADS * KH, KH), (HEADS * VH, VH)).unwrap();
        assert_eq!((f.keys().width, f.width), (HEADS * KH, HEADS * VH));
        let mut c = KvCache::new(f, 2);
        let rows: Vec<(Vec<f32>, Vec<f32>)> =
            (0..3).map(|_| (r.floats(HEADS * KH, 1.0), r.floats(HEADS * VH, 1.0))).collect();
        for layer in 0..2 {
            for (pos, (k, v)) in rows.iter().enumerate() {
                c.write(layer, pos, k, v);
            }
        }
        let woken = KvCache::from_image(&c.image().unwrap(), None).unwrap();
        assert_eq!(woken.format, f);
        // Each head reads back exactly what its format makes of the row.
        let coded = |f: KvFormat, x: &[f32], first: usize, n: usize| {
            let mut row = vec![0u8; f.row_bytes()];
            f.encode(x, &mut row);
            let mut out = vec![0f32; n];
            f.decode(&SCALAR, &row, first, &mut out);
            out
        };
        for cache in [&c, &woken] {
            for (pos, (k, v)) in rows.iter().enumerate() {
                for h in 0..HEADS {
                    let (mut kh, mut vh) = (vec![0f32; KH], vec![0f32; VH]);
                    cache.key(&SCALAR, 1, pos, h, &mut kh);
                    cache.value(&SCALAR, 1, pos, h, &mut vh);
                    assert_eq!(kh, coded(f.keys(), k, h * KH, KH), "{bits:?} key {pos} {h}");
                    assert_eq!(vh, coded(f, v, h * VH, VH), "{bits:?} value {pos} {h}");
                }
            }
        }
    }
}
