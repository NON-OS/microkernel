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
use std::cell::RefCell;
use std::path::Path;
use tide_engine::gguf::{Gguf, GgufError};
use tide_engine::model::{Config, ModelRefs};
use tide_engine::tide::{Held, Hooks, Plan, Prefetch, Recent};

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
    /// for direct reads.
    pub fn open(path: &Path) -> Result<(Config, ModelRefs, Plan, Direct), String> {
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

/// What a streamed run keeps in memory: whole units held (`held=<MiB>`)
/// and routed experts kept across waves (`cache=<MiB>`), predicted and
/// read ahead with `predict`.
pub struct Keeping {
    pub held: Option<Held>,
    pub recent: Option<RefCell<Recent>>,
}

/// The MiB a `<key>=<MiB>` word among `words` names, as bytes.
fn mib(words: &[String], key: &str) -> Result<Option<u64>, String> {
    let word = words.iter().find_map(|w| w.strip_prefix(key)?.strip_prefix('='));
    word.map(|m| m.parse::<u64>().map(|m| m << 20).map_err(|_| format!("{key}: not a number: {m}")))
        .transpose()
}

impl Keeping {
    /// From `words`, the units held read from `io` now.
    pub fn from_words(words: &[String], plan: &Plan, io: &mut Direct) -> Result<Keeping, String> {
        let held = match mib(words, "held")? {
            Some(b) => Some(Held::load(plan, io, b).map_err(|e| format!("held: {e:?}"))?),
            None => None,
        };
        let predict = words.iter().any(|w| w == "predict");
        let recent = mib(words, "cache")?.map(|b| match predict {
            true => Recent::new(b).predicting(),
            false => Recent::new(b),
        });
        Ok(Keeping { held, recent: recent.map(RefCell::new) })
    }

    pub fn hooks(&self) -> Hooks<'_> {
        Hooks { held: self.held.as_ref(), recent: self.recent.as_ref(), ..Hooks::default() }
    }

    /// What was kept and read, after a run that read `read` bytes.
    pub fn said(&self, read: u64) -> String {
        let held = self.held.as_ref().map_or((0, 0), |h| (h.count(), h.bytes() >> 20));
        let mut out = format!("units held {} ({} MiB); read {} MiB", held.0, held.1, read >> 20);
        if let Some(r) = &self.recent {
            let r = r.borrow();
            out += &format!(
                "; experts kept {} MiB: {} hits, {} misses; {} predicted, {} used",
                r.held() >> 20,
                r.hits,
                r.misses,
                r.predicted,
                r.predicted_used
            );
        }
        out
    }
}
