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
//! Inference records as files: the body the record call of the engine replies
//! with, the head and then the two token streams.

use nonos_hash::Sha256;
use std::io::Read;
use std::path::Path;
use tide_abi::{Body, Reader, RecordHead, Writer};

/// The SHA-256 of the file of a model: the digest a receipt names it by.
pub fn file_sha256(path: &Path) -> Result<[u8; 32], String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (mut h, mut buf) = (Sha256::new(), vec![0u8; 1 << 22]);
    loop {
        match f.read(&mut buf).map_err(|e| format!("{}: {e}", path.display()))? {
            0 => return Ok(h.finalize()),
            n => h.update(&buf[..n]),
        }
    }
}

pub fn encode(head: &RecordHead, context: &[u32], output: &[u32]) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; RecordHead::SIZE + 4 * (context.len() + output.len())];
    let mut w = Writer::new(&mut buf);
    head.put(&mut w).map_err(|e| format!("{e:?}"))?;
    w.tokens(context).and_then(|()| w.tokens(output)).map_err(|e| format!("{e:?}"))?;
    Ok(buf)
}

pub fn decode(bytes: &[u8]) -> Result<(RecordHead, Vec<u32>, Vec<u32>), String> {
    let mut r = Reader::new(bytes);
    let head = RecordHead::get(&mut r).map_err(|e| format!("record head: {e:?}"))?;
    let context = r.tokens(head.n_context).map_err(|e| format!("context: {e:?}"))?.iter().collect();
    let output =
        r.tokens(head.receipt.n_output).map_err(|e| format!("output: {e:?}"))?.iter().collect();
    r.finish().map_err(|e| format!("record: {e:?}"))?;
    Ok((head, context, output))
}
