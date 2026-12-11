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
//! A model opened to ride the tide: its header read through the direct
//! reader, its plan made, nothing else loaded.

use crate::direct::{open, Direct};
use std::path::Path;
use tide_engine::gguf::{Gguf, GgufError};
use tide_engine::model::{Config, ModelRefs};
use tide_engine::tide::{Plan, Prefetch};

/// The header is read in pieces this large until it parses.
const HEAD_STEP: usize = 16 << 20;

pub struct Streamed;

impl Streamed {
    pub fn open(path: &Path) -> Result<(Config, ModelRefs, Plan, Direct), String> {
        let file = open(path, true).map_err(|e| format!("{}: {e}", path.display()))?;
        let size = file.metadata().map_err(|e| e.to_string())?.len() as usize;
        let mut io = Direct::new(file);
        let mut head = Vec::new();
        let g = loop {
            head.resize((head.len() + HEAD_STEP).min(size), 0);
            io.read_at(0, &mut head).map_err(|e| format!("header: {e:?}"))?;
            match Gguf::parse(&head) {
                Err(GgufError::Short) if head.len() < size => continue,
                r => break r.map_err(|e| format!("header: {e:?}"))?,
            }
        };
        let cfg = Config::read(&g).map_err(|e| format!("config: {e:?}"))?;
        let refs = ModelRefs::read(&g, &cfg).map_err(|e| format!("tensors: {e:?}"))?;
        let plan = Plan::new(&refs, &mut io).map_err(|e| format!("plan: {e:?}"))?;
        Ok((cfg, refs, plan, io))
    }
}
