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

//! Kernels::rows16 and Kernels::batch with any kind, row length and
//! activation length, on every class this CPU runs, the tile kernels
//! included. The weights and the packed batch end where a page the process
//! may not read begins, so a read past either faults: AddressSanitizer
//! cannot see the tile loads, which are inline assembly. The first bytes
//! pick the kind, the rows' blocks and extra bytes, the activations'
//! blocks and how many there are; the rest, repeated, are the weights and
//! the activations' values. Where every activation has as many values as a
//! row, sixteen rows at a time give the batched bits of each row; otherwise the
//! rows are not tiled, and the batched kernels may refuse a row longer than
//! an activation with a panic, never with a read past it.

#![no_main]

mod guarded;

use guarded::Guarded;
use libfuzzer_sys::fuzz_target;
use tide_engine::kernels::{pack, row_values, BatchKind, Kernels, TILE_ROWS};
use tide_engine::quant::{Act, GgmlType};
use tide_engine::CpuClass;

const KINDS: [(BatchKind, GgmlType, usize, usize); 4] = [
    (BatchKind::Q8_0, GgmlType::Q8_0, 32, 34),
    (BatchKind::Q5_0, GgmlType::Q5_0, 32, 22),
    (BatchKind::Q4K, GgmlType::Q4K, 256, 144),
    (BatchKind::Q6K, GgmlType::Q6K, 256, 210),
];

fn classes() -> impl Iterator<Item = &'static Kernels> {
    CpuClass::ALL.iter().filter_map(|c| tide_bench::table(*c))
}

fuzz_target!(|input: &[u8]| {
    let [pick, rows, acts_at, count, rest @ ..] = input else { return };
    if rest.is_empty() {
        return;
    }
    let (kind, ty, values, block) = KINDS[(pick & 3) as usize];
    let row_bytes =
        (1 + (rows & 3) as usize) * block + if rows & 4 != 0 { (rows >> 3) as usize } else { 0 };
    let len = (1 + (acts_at & 3) as usize) * values;
    let n = 1 + (count % 20) as usize;
    let mut bytes = rest.iter().copied().cycle();
    let w: Vec<u8> = bytes.by_ref().take(TILE_ROWS * row_bytes).collect();
    let acts: Vec<Act> = (0..n)
        .map(|_| {
            let x: Vec<f32> = bytes.by_ref().take(len).map(|b| f32::from(b as i8) / 64.0).collect();
            Act::quantize(ty, &x)
        })
        .collect();
    let (kind_of, act_rows) = Act::rows(&acts).expect("a batched kind");
    assert_eq!(kind_of, kind);
    let w = Guarded::new(&w);
    let packed = Guarded::new(&pack(&act_rows, len));
    let whole = row_values(kind, row_bytes) == Some(len);
    for k in classes() {
        let mut out = vec![0f32; TILE_ROWS * n];
        if whole {
            k.rows16(kind, w.get(), row_bytes, &act_rows, packed.get(), &mut out);
            let mut one = vec![0f32; n];
            for (r, row) in w.get().chunks_exact(row_bytes).enumerate() {
                k.batch(kind, row, &act_rows, &mut one);
                let same = one
                    .iter()
                    .zip(&out[r * n..])
                    .all(|(a, b)| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()));
                assert!(same, "{:?} {kind:?} row {r}", k.class);
            }
        } else {
            // Not tiled: the batched kernels take each row, and their
            // checked slices may refuse a row longer than an activation
            // with a panic. A panic is that refusal; a fault is a read
            // past the weights or the batch, and fails the run.
            let hook = std::panic::take_hook();
            std::panic::set_hook(Box::new(|_| {}));
            let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                k.rows16(kind, w.get(), row_bytes, &act_rows, packed.get(), &mut out)
            }));
            std::panic::set_hook(hook);
            let short = row_values(kind, row_bytes - row_bytes % block).is_some_and(|v| len < v);
            assert!(
                run.is_ok() || short,
                "{:?} {kind:?}: a panic with no row longer than its activations",
                k.class
            );
        }
    }
});
