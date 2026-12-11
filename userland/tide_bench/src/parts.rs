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

use crate::direct::ALIGN;
use std::fs::File;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use tide_engine::tide::{IoError, SpanBuf};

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

/// Reads `start..end` of the span into `buf`, widened to whole aligned
/// blocks (O_DIRECT reads nothing else); bytes past the end of a part are zero.
pub fn fill(parts: &[Part], start: u64, end: u64, buf: &mut SpanBuf) -> Result<(), IoError> {
    let base = start / ALIGN * ALIGN;
    let len = (end - base).div_ceil(ALIGN) * ALIGN;
    buf.bytes.resize(len as usize + ALIGN as usize, 0);
    buf.start = (ALIGN as usize - buf.bytes.as_ptr() as usize % ALIGN as usize) % ALIGN as usize;
    buf.base = base;
    buf.len = len as usize;
    let window = &mut buf.bytes[buf.start..buf.start + buf.len];
    window.fill(0);
    for p in parts {
        let (from, to) = (base.max(p.start), (base + len).min(p.start + p.len));
        if from >= to {
            continue;
        }
        // Both ends of the read are aligned in the part, as O_DIRECT needs;
        // its last block may run past the end of the file, where reads stop.
        let ask = (to - from).div_ceil(ALIGN) * ALIGN;
        let at0 = (from - base) as usize;
        let mut got = 0usize;
        while (got as u64) < to - from {
            let into = &mut window[at0 + got..at0 + ask as usize];
            match p.file.read_at(into, from - p.start + got as u64) {
                Ok(0) => return Err(IoError::Range),
                Ok(n) => got += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return Err(IoError::Device),
            }
        }
    }
    if parts.last().is_none_or(|p| end > p.start + p.len) {
        return Err(IoError::Range);
    }
    Ok(())
}
