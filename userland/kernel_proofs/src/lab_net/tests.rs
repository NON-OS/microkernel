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

use super::rule::{spawn_lab_mask, RAW_NET};
use std::collections::BTreeMap;

mod gates;
mod spawn_specs;
mod token_writers;

const ROOT: &str = "../..";

fn read(rel: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/{rel}")).unwrap()
}

fn bits() -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    for l in read("src/capabilities/types/defs.rs").lines().map(str::trim) {
        if let Some((name, rest)) = l.split_once(" = 1 << ") {
            out.insert(
                name.to_string(),
                1u64 << rest.trim_end_matches(',').parse::<u32>().unwrap(),
            );
        }
    }
    out
}

#[test]
fn the_restated_bits_are_the_kernels() {
    let k = bits();
    assert_eq!(RAW_NET, k["RawNetInject"] | k["RawNetCapture"]);
    assert_eq!(RAW_NET.count_ones(), 2);
}

#[test]
fn outside_a_lab_no_spawn_keeps_a_raw_bit_and_nothing_else_is_touched() {
    let mut x = 7u64;
    for i in 0..20_000u64 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let caps = if i < 64 { 1 << i } else { x };
        let std = spawn_lab_mask(caps, false);
        assert_eq!(std & RAW_NET, 0, "{caps:#x}");
        assert_eq!(std, caps & !RAW_NET, "{caps:#x}: only the raw bits are touched");
        assert_eq!(spawn_lab_mask(caps, true), caps, "{caps:#x}: a lab build keeps them");
    }
    assert_eq!(spawn_lab_mask(u64::MAX, false), !RAW_NET);
}
