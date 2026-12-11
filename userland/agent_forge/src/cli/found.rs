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

//! The files of the shipped models, found in the models folder by what
//! MODELS.md pins: the size of each part to find them, the SHA-256 of the
//! first part to take them. A file is never taken by its name alone.

use std::fs;
use std::path::{Path, PathBuf};

use tide_bench::parts::paths;
use tide_engine::catalogue::{Entry, MODELS};

use super::shipped::Agents;

/// The first file of `tier` in `dir`: a `.gguf` file of the pinned size
/// whose later parts, named after it as gguf-split names them, are there
/// with theirs.
pub fn find(dir: &Path, tier: &str) -> Result<PathBuf, String> {
    let parts: Vec<&Entry> = MODELS.iter().filter(|e| e.tier == tier).collect();
    let first = parts.first().ok_or(format!("{tier} is not in the model set"))?;
    let listed = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files: Vec<PathBuf> = listed
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "gguf"))
        .collect();
    files.sort();
    let sized = |p: &Path, bytes: u64| fs::metadata(p).is_ok_and(|m| m.len() == bytes);
    let whole = |p: &PathBuf| {
        let all = paths(p);
        all.len() == parts.len() && all.iter().zip(&parts).all(|(f, e)| sized(f, e.bytes))
    };
    files.into_iter().find(whole).ok_or_else(|| {
        format!(
            "{tier} is not in {}: no .gguf file of {} bytes{} (MODELS.md pins it as {}); \
             put it there, name the folder with --models-dir, or name models with --models",
            dir.display(),
            first.bytes,
            if parts.len() > 1 { " with its later parts beside it" } else { "" },
            first.file
        )
    })
}

/// The models list of a class, a `<tier> tide <file>` line for each tier.
pub fn shipped_list(dir: &Path, agents: &Agents) -> Result<String, String> {
    agents.tiers().map(|t| Ok(format!("{t} tide {}\n", find(dir, t)?.display()))).collect()
}

/// Refuses a lock (`pins`) one of whose shipped models is not the file
/// MODELS.md pins: found by its size, it is taken only by its digest.
pub fn pinned(lock: &str) -> Result<(), String> {
    for line in lock.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [_, model, _, sha, ..] = words.as_slice() else { continue };
        match MODELS.iter().find(|e| e.tier == *model) {
            Some(e) if e.sha256 != *sha => {
                return Err(format!(
                    "the file found for {model} has SHA-256 {sha}, not {}",
                    e.sha256
                ))
            }
            _ => {}
        }
    }
    Ok(())
}
