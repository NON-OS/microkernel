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

//! The AVI demuxer on bytes nobody vouched for: the whole-file parse, the
//! split parse the player uses on a file read in two parts, and the chunk
//! walk. None panics; every chunk the walk yields lies inside the bytes it
//! was given; a file accepted whole has a frame index no larger than its
//! idx1 table allows, and a frame rate that a zero scale cannot divide by.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_avi::{chunks, movi_span, AviFile};

fuzz_target!(|data: &[u8]| {
    let base = data.as_ptr() as usize;
    for c in chunks(data) {
        let at = c.data.as_ptr() as usize;
        assert!(at >= base && at + c.data.len() <= base + data.len());
    }
    if let Ok(f) = AviFile::parse(data) {
        assert!(!f.index.is_empty());
        assert!(f.index.len() <= data.len() / 16);
        let _ = f.fps_milli();
    }
    if data.len() > 2 {
        let cut = data[0] as usize % data.len();
        let (head, rest) = data.split_at(cut);
        if movi_span(head).is_ok() {
            let _ = AviFile::parse_parts(head, rest);
        }
    }
});
