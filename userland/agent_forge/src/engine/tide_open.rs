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
//! A model Tide is to run, read into memory: its file and shape, the
//! vocabulary its file carries, and its SHA-256, the name receipts give it.

use std::path::Path;

use agent_tokens::Vocab;
use nonos_hash::Sha256;
use tide_bench::Loaded;
use tide_engine::gguf::Gguf;

/// One model in memory: its file and shape, its vocabulary, its SHA-256.
pub struct Open {
    pub name: String,
    pub model: Loaded,
    pub vocab: Vocab,
    pub sha256: [u8; 32],
}

pub fn open(name: &str, path: &Path) -> Result<Open, String> {
    let model = Loaded::open(path)?;
    let g = Gguf::parse(&model.file).map_err(|e| format!("{}: {e:?}", path.display()))?;
    let vocab = Vocab::read(&g).map_err(|e| format!("{}: {e:?}", path.display()))?;
    let mut h = Sha256::new();
    h.update(&model.file);
    Ok(Open { name: name.into(), model, vocab, sha256: h.finalize() })
}
