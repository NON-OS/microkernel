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

use std::path::Path;
use tide_engine::gguf::Gguf;
use tide_engine::model::{Config, ModelRefs};

pub struct Loaded {
    pub file: Vec<u8>,
    pub cfg: Config,
    pub refs: ModelRefs,
}

impl Loaded {
    pub fn open(path: &Path) -> Result<Loaded, String> {
        let file = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let g = Gguf::parse(&file).map_err(|e| format!("{}: {e:?}", path.display()))?;
        let cfg = Config::read(&g).map_err(|e| format!("{}: config {e:?}", path.display()))?;
        let refs =
            ModelRefs::read(&g, &cfg).map_err(|e| format!("{}: tensors {e:?}", path.display()))?;
        Ok(Loaded { file, cfg, refs })
    }
}
