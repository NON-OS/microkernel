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
//! The metadata of a model alone: the header of its first (or only) file, read
//! until it parses, without the tensors.

use std::fs::File;
use std::os::unix::fs::FileExt;
use std::path::Path;
use tide_engine::gguf::{Gguf, GgufError};

const STEP: usize = 16 << 20;

pub fn header(path: &Path) -> Result<Gguf, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let len = file.metadata().map_err(|e| e.to_string())?.len() as usize;
    let mut size = 0;
    loop {
        size = (size + STEP).min(len);
        let mut head = vec![0; size];
        file.read_exact_at(&mut head, 0).map_err(|e| format!("{}: {e}", path.display()))?;
        match Gguf::parse(&head) {
            Err(GgufError::Short) if size < len => continue,
            r => return r.map_err(|e| format!("{}: {e:?}", path.display())),
        }
    }
}
