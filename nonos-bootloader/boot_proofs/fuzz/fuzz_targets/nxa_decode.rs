// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Any bytes as an NXA image: the decoder never panics or reads outside the
//! input, and what it accepts is a whole picture, every pixel opaque, no
//! larger than the body it came from can fill.

#![no_main]

use boot_proofs::tui::nxa::{decode, MAX_H, MAX_W};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|b: &[u8]| {
    if let Some(a) = decode(b) {
        assert!((1..=MAX_W).contains(&a.w) && (1..=MAX_H).contains(&a.h));
        assert_eq!(a.px.len(), a.w * a.h);
        assert!(a.px.iter().all(|p| p >> 24 == 0xFF));
        /* A macroblock takes 12 bits at least. */
        assert!(a.w.div_ceil(16) * a.h.div_ceil(16) * 12 <= b.len() * 8);
    }
});
