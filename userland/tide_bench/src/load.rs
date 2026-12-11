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
//! A whole GGUF model read into memory and opened.

use crate::parts::paths;
use std::io::Read;
use std::path::Path;
use tide_engine::gguf::Gguf;
use tide_engine::model::{Config, ModelRefs};

pub struct Loaded {
    /// The files of the model laid where the engine expects them.
    pub file: Vec<u8>,
    pub cfg: Config,
    pub refs: ModelRefs,
}

impl Loaded {
    /// The model whose first (or only) file is `path`, read into memory.
    pub fn open(path: &Path) -> Result<Loaded, String> {
        let paths = paths(path);
        let mut lens = Vec::new();
        for p in &paths {
            lens.push(std::fs::metadata(p).map_err(|e| format!("{}: {e}", p.display()))?.len());
        }
        let starts = Gguf::part_starts(&lens);
        // One buffer of the whole size, each part read straight into its
        // place: reading a part whole and then copying it in held two of it
        // at once, 16 GB for the 8 GB first part of a 9 GB model.
        let size = starts.last().zip(lens.last()).map_or(0, |(s, l)| s + l);
        let mut file = vec![0u8; usize::try_from(size).map_err(|e| e.to_string())?];
        let mut heads = Vec::new();
        for ((p, start), len) in paths.iter().zip(&starts).zip(&lens) {
            let at = *start as usize..(*start + *len) as usize;
            std::fs::File::open(p)
                .and_then(|mut f| f.read_exact(&mut file[at]))
                .map_err(|e| format!("{}: {e}", p.display()))?;
            let g = Gguf::parse(&file[*start as usize..])
                .map_err(|e| format!("{}: {e:?}", p.display()))?;
            heads.push((g, *len));
        }
        let g = Gguf::join(heads).map_err(|e| format!("{}: parts {e:?}", path.display()))?;
        let cfg = Config::read(&g).map_err(|e| format!("{}: config {e:?}", path.display()))?;
        let refs =
            ModelRefs::read(&g, &cfg).map_err(|e| format!("{}: tensors {e:?}", path.display()))?;
        Ok(Loaded { file, cfg, refs })
    }
}
