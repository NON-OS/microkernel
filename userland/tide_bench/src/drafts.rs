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
//! The draft a speculative run names: a model file, or `self:<layers>`,
//! the model itself keeping only those layers (T21), as `0-13` or
//! `0,2,4`; and the sessions' outputs printed with their digests.

use crate::Loaded;
use std::path::Path;
use tide_abi::token_digest;
use tide_engine::engine::Engine;
use tide_engine::model::{self_draft_sha256, skipping, Config, ModelRefs};

/// The layers `self:<layers>` names: ranges `a-b` (inclusive) and single
/// layers, comma-separated.
pub fn layers(spec: &str) -> Result<Vec<usize>, String> {
    let num = |s: &str| s.parse::<usize>().map_err(|_| format!("{s}: not a layer"));
    let mut out = Vec::new();
    for part in spec.split(',') {
        match part.split_once('-') {
            Some((a, b)) => out.extend(num(a)?..=num(b)?),
            None => out.push(num(part)?),
        }
    }
    Ok(out)
}

/// The draft file, configuration, tensors and digest. A model file
/// digest is left to the caller (zero); a self-draft names the layers.
pub fn open(draft: &str, model: &str) -> Result<(Loaded, Config, ModelRefs, [u8; 32]), String> {
    let Some(spec) = draft.strip_prefix("self:") else {
        let d = Loaded::open(Path::new(draft))?;
        let (cfg, refs) = (d.cfg, d.refs.clone());
        return Ok((d, cfg, refs, [0; 32]));
    };
    let keep = layers(spec)?;
    let d = Loaded::open(Path::new(model))?;
    let (cfg, refs) =
        skipping(&d.cfg, &d.refs, &keep).map_err(|e| format!("self:{spec}: {e:?}"))?;
    let sha = self_draft_sha256(&[0; 32], &keep);
    Ok((d, cfg, refs, sha))
}

/// The output of each session: its length, first tokens and digest.
pub fn outputs(e: &mut Engine, sessions: &[u64]) -> Result<(), String> {
    for &s in sessions {
        let (out, ..) = e.poll(s, usize::MAX).map_err(|e| format!("poll: {e}"))?;
        let d = token_digest(out.iter().copied());
        let first = &out[..out.len().min(8)];
        println!(
            "session {s}: {} tokens, first {first:?}, digest {:02x}{:02x}{:02x}{:02x}",
            out.len(),
            d[0],
            d[1],
            d[2],
            d[3]
        );
    }
    Ok(())
}
