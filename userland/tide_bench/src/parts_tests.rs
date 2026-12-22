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
//! The sibling files of a split model are found from the first, and a span read
//! across two parts gives the bytes of each part where the engine places them
//! and zeros between; a span past the last part is refused.

use crate::parts::{fill, fill_in, paths, Part};
use std::path::{Path, PathBuf};
use tide_engine::gguf::Gguf;
use tide_engine::tide::{IoError, SpanBuf};

#[test]
fn siblings_by_name() {
    let first = Path::new("/m/qwen2.5-coder-32b-q4_k_m-00001-of-00003.gguf");
    let want: Vec<PathBuf> = (1..=3)
        .map(|k| PathBuf::from(format!("/m/qwen2.5-coder-32b-q4_k_m-0000{k}-of-00003.gguf")))
        .collect();
    assert_eq!(paths(first), want);
    for whole in ["/m/Qwen3-0.6B-Q8_0.gguf", "/m/x-00002-of-00003.gguf", "/m/x-1-of-3.gguf"] {
        assert_eq!(paths(Path::new(whole)), vec![PathBuf::from(whole)], "{whole}");
    }
}

#[test]
fn spans_cross_parts() {
    let dir = std::env::temp_dir().join(format!("tide-parts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bytes: [Vec<u8>; 2] =
        [(0..70_000u32).map(|i| (i % 251) as u8 + 1).collect(), vec![7; 5000]];
    let lens = [bytes[0].len() as u64, bytes[1].len() as u64];
    let starts = Gguf::part_starts(&lens);
    let parts: Vec<Part> = bytes
        .iter()
        .zip(starts.iter().zip(lens))
        .enumerate()
        .map(|(k, (b, (start, len)))| {
            let p = dir.join(format!("p{k}"));
            std::fs::write(&p, b).unwrap();
            Part { start: *start, len, file: crate::direct::open(&p, false).unwrap() }
        })
        .collect();
    let (from, to) = (65_000, starts[1] + 4000);
    // Whole spans, and pieces of one to three blocks read one or many at
    // once, into a buffer left full of other bytes, so a gap not zeroed shows.
    for (piece, lanes) in [(0, 0), (4096, 1), (4096, 8), (8192, 3), (12_288, 2)] {
        let mut buf = SpanBuf::new();
        buf.bytes = vec![0xaa; 1 << 20];
        match piece {
            0 => fill(&parts, from, to, &mut buf).unwrap(),
            n => fill_in(&parts, (from, to), &mut buf, (n, lanes)).unwrap(),
        }
        let at = |o: u64| buf.data()[(o - buf.base) as usize];
        for o in from..to {
            let want = match o {
                o if o < lens[0] => bytes[0][o as usize],
                o if o < starts[1] => 0,
                o => bytes[1][(o - starts[1]) as usize],
            };
            assert_eq!(at(o), want, "offset {o}, pieces of {piece} by {lanes}");
        }
    }
    let mut buf = SpanBuf::new();
    assert_eq!(fill(&parts, starts[1], starts[1] + 5001, &mut buf).err(), Some(IoError::Range));
    std::fs::remove_dir_all(&dir).unwrap();
}
