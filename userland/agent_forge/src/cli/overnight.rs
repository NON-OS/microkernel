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

//! `forge report <runs>`: the overnight report. Every run under a folder,
//! each claim beside the record of the log that says it (its number and
//! the first half of its link hash), so a reader can open the log at that
//! record with `forge replay`. A run whose log does not read back or
//! replay is named as refused and nothing else is said of it; a run is
//! counted shipped only when `forge verify` would pass on it.

use std::fs;
use std::path::{Path, PathBuf};

use super::overnight_run::one;

/// The folders with a log: `runs` itself when it is a run, else each
/// folder directly in it that is one, in name order.
fn found(runs: &Path) -> Result<Vec<PathBuf>, String> {
    if runs.join("log.ntge").is_file() {
        return Ok(vec![runs.to_path_buf()]);
    }
    let listed = fs::read_dir(runs).map_err(|e| format!("{}: {e}", runs.display()))?;
    let mut dirs = listed
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", runs.display()))?;
    dirs.retain(|d| d.join("log.ntge").is_file());
    dirs.sort();
    Ok(dirs)
}

pub fn report(runs: &Path) -> Result<String, String> {
    let dirs = found(runs)?;
    if dirs.is_empty() {
        return Err(format!("{}: no run with a log.ntge", runs.display()));
    }
    let (mut shipped, mut open, mut refused, mut tokens) = (0u32, 0u32, 0u32, 0u64);
    let mut out = String::new();
    for dir in &dirs {
        let name = dir
            .file_name()
            .map_or_else(|| dir.display().to_string(), |n| n.to_string_lossy().into_owned());
        match one(dir) {
            Ok(t) => {
                let how = if t.shipped { "shipped and verified" } else { "not shipped" };
                out += &format!("{name}: {how}\n{}", t.lines);
                tokens += t.tokens;
                shipped += u32::from(t.shipped);
                open += u32::from(!t.shipped);
            }
            Err(why) => {
                refused += 1;
                out += &format!("{name}: refused, {why}; nothing of it is reported\n");
            }
        }
    }
    out += &format!(
        "runs {}: shipped and verified {shipped}, not shipped {open}, refused {refused}; \
         {tokens} tokens\n",
        dirs.len()
    );
    Ok(out)
}
