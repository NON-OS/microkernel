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
//! The delta encoder against any base and target (the first two bytes
//! split the input into the two): it always finds a delta when unbounded,
//! that delta rebuilds the target exactly, and a bound is never exceeded.

#![no_main]
use libfuzzer_sys::fuzz_target;
use nonos_git::{apply_delta, encode_delta};

fuzz_target!(|data: &[u8]| {
    let Some((len, rest)) = data.split_first_chunk::<2>() else { return };
    let cut = usize::from(u16::from_le_bytes(*len)).min(rest.len());
    let (base, target) = rest.split_at(cut);
    let delta = encode_delta(base, target, usize::MAX).expect("an unbounded delta");
    assert_eq!(apply_delta(base, &delta).expect("applies"), target);
    let bound = delta.len() / 2;
    if let Some(small) = encode_delta(base, target, bound) {
        assert!(small.len() <= bound);
    }
});
