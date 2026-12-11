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

//! The SHA-256 of a file, read a megabyte at a time: a model is larger
//! than is worth holding whole only to hash it.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use agent_graph::hash::hex;
use nonos_hash::Sha256;

/// The digest of the file at `path`, as lower-case hex.
pub fn digest(path: &Path) -> Result<String, String> {
    let err = |e: io::Error| format!("{}: {e}", path.display());
    let mut f = File::open(path).map_err(err)?;
    let (mut h, mut buf) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        match f.read(&mut buf).map_err(err)? {
            0 => break,
            n => h.update(&buf[..n]),
        }
    }
    Ok(String::from_utf8_lossy(&hex(&h.finalize())).into_owned())
}
