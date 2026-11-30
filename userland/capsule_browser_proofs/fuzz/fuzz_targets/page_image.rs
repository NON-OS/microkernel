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

//! Any bytes as an image a page serves, through the browser's own decode
//! path: the natural size from the header, the size a display hint asks
//! for, then SVG rasterizing, the icon directory, JPEG, WebP (VP8 and
//! VP8L) or a whole PNG, GIF or BMP, box-filtered down. Nothing may panic
//! or run on (a hang is a libFuzzer timeout), and an image that decodes
//! holds exactly its width times its height in pixels.

#![no_main]

use capsule_browser_proofs::browser::image::decode::decode_body;
use libfuzzer_sys::fuzz_target;

const HINTS: [(u32, u32); 4] = [(0, 0), (16, 16), (300, 150), (4096, 4096)];

fuzz_target!(|data: &[u8]| {
    let Some((&pick, body)) = data.split_first() else { return };
    let hint = HINTS[pick as usize % HINTS.len()];
    if let Ok(d) = decode_body(body, hint) {
        assert!(d.w > 0 && d.h > 0, "an empty image decoded");
        assert_eq!(d.px.len(), d.w as usize * d.h as usize);
    }
});
