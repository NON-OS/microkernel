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
//! A rewritten model file written out: its header, then each piece copied
//! from the source file or written as zeros.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::os::unix::fs::FileExt;
use std::path::Path;
use tide_engine::gguf::Piece;

/// Writes `pieces` after `header`, copying from `src`.
pub fn write(out: &Path, header: &[u8], pieces: &[Piece], src: &File) -> std::io::Result<()> {
    let mut w = BufWriter::with_capacity(8 << 20, File::create(out)?);
    w.write_all(header)?;
    let mut buf = vec![0u8; 8 << 20];
    for p in pieces {
        match p {
            Piece::Zeros(n) => w.write_all(&vec![0u8; *n as usize])?,
            Piece::Copy { from, len } => {
                let mut at = 0u64;
                while at < *len {
                    let n = (len - at).min(buf.len() as u64) as usize;
                    src.read_exact_at(&mut buf[..n], from + at)?;
                    w.write_all(&buf[..n])?;
                    at += n as u64;
                }
            }
        }
    }
    w.flush()
}
