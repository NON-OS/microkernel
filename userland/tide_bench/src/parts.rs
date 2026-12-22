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
//! The files of a model, read as the one span the engine sees: a whole file, or
//! the parts gguf-split names PREFIX-00001-of-0000N.gguf, each placed where
//! `Gguf::part_starts` says, the gaps between them zero.

pub use crate::parts_layout::{layout, Piece, PIECE};
pub use crate::parts_read::{fill, fill_in, read_piece};
use std::fs::File;
use std::path::{Path, PathBuf};

/// The files of the model whose first (or only) file is `first`.
pub fn paths(first: &Path) -> Vec<PathBuf> {
    // A name that is not UTF-8, or not the split form of llama.cpp, is one file.
    let stem = first.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".gguf"));
    let Some(stem) = stem else { return vec![first.to_path_buf()] };
    let tail = stem.rsplitn(4, '-').collect::<Vec<_>>();
    match tail.as_slice() {
        [count, "of", "00001", prefix] if count.len() == 5 => match count.parse::<usize>() {
            Ok(n) if n >= 1 => (1..=n)
                .map(|k| first.with_file_name(format!("{prefix}-{k:05}-of-{count}.gguf")))
                .collect(),
            _ => vec![first.to_path_buf()],
        },
        _ => vec![first.to_path_buf()],
    }
}

/// A part: where the span places it, its length, and the open file.
pub struct Part {
    pub start: u64,
    pub len: u64,
    pub file: File,
}
