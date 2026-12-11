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

//! The models list of a run: the file `--models` names, or, when the user
//! names none, the shipped set of the class of this machine (`--class`,
//! else by its free memory), found in the models folder: `--models-dir`,
//! else `$NONOS_MODELS`, else `~/.nonos/models`.

use std::env;
use std::fs;
use std::path::PathBuf;

use super::args::Args;
use super::found::shipped_list;
use super::memory::free_mib;
use super::shipped::{agents_for, agents_named, Agents};

/// The shipped agents this run uses: none when `--models` names a list.
pub fn shipped(a: &Args) -> Result<Option<&'static Agents>, String> {
    if a.get("models").is_some() {
        return Ok(None);
    }
    match a.get("class") {
        Some(class) => agents_named(class),
        None => agents_for(free_mib()?),
    }
    .map(Some)
}

pub fn models_dir(a: &Args) -> PathBuf {
    if let Some(dir) = a.get("models-dir") {
        return dir.into();
    }
    if let Some(dir) = env::var_os("NONOS_MODELS") {
        return dir.into();
    }
    PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".nonos/models")
}

/// The models list as text, one model per line (`cli::engine` reads it).
pub fn models_list(a: &Args) -> Result<String, String> {
    match shipped(a)? {
        Some(agents) => shipped_list(&models_dir(a), agents),
        None => {
            let file = a.need("models")?;
            fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))
        }
    }
}
