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
use crate::parts::{paths, Part};
use std::path::Path;
use tide_engine::gguf::{Gguf, GgufError};
use tide_engine::model::{Config, ModelRefs};
use tide_engine::tide::{Plan, Prefetch};

const HEAD_STEP: usize = 16 << 20;

pub struct Streamed;

/// The header of the part at `start`, read until it parses.
fn header(io: &mut Direct, start: u64, len: u64) -> Result<Gguf, String> {
    let mut size = 0;
    loop {
        size = (size + HEAD_STEP).min(len as usize);
        let mut head = vec![0; size];
        io.read_at(start, &mut head).map_err(|e| format!("header: {e:?}"))?;
        match Gguf::parse(&head) {
            Err(GgufError::Short) if size < len as usize => continue,
            r => return r.map_err(|e| format!("header: {e:?}")),
        }
    }
}

impl Streamed {
    /// The model whose first (or only) file is `path`, its files opened
    /// for direct reads, one in flight at a time.
    pub fn open(path: &Path) -> Result<(Config, ModelRefs, Plan, Direct), String> {
        Streamed::open_at_depth(path, 1)
    }

    /// As `open`, with up to `depth` reads in flight at once.
    pub fn open_at_depth(
        path: &Path,
        depth: usize,
    ) -> Result<(Config, ModelRefs, Plan, Direct), String> {
        let mut files = Vec::new();
        for p in paths(path) {
            let file = open(&p, true).map_err(|e| format!("{}: {e}", p.display()))?;
            let len = file.metadata().map_err(|e| e.to_string())?.len();
            files.push((file, len));
        }
        let lens: Vec<u64> = files.iter().map(|(_, len)| *len).collect();
        let starts = Gguf::part_starts(&lens);
        let parts = files.into_iter().zip(&starts);
        let mut io = Direct::new(
            parts.map(|((file, len), start)| Part { start: *start, len, file }).collect(),
            depth,
        );
        let mut heads = Vec::new();
        for (start, len) in starts.iter().zip(&lens) {
            heads.push((header(&mut io, *start, *len)?, *len));
        }
        let g = Gguf::join(heads).map_err(|e| format!("parts: {e:?}"))?;
        let cfg = Config::read(&g).map_err(|e| format!("config: {e:?}"))?;
        let refs = ModelRefs::read(&g, &cfg).map_err(|e| format!("tensors: {e:?}"))?;
        let plan = Plan::new(&refs, &mut io).map_err(|e| format!("plan: {e:?}"))?;
        Ok((cfg, refs, plan, io))
    }
}
