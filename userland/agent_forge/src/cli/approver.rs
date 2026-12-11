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

//! The key approvals are recorded under: the one `--approver` names, else
//! the key of this user, kept in `~/.nonos/forge/approver` and made the
//! first time it is needed. It names who approved the sealed tests in the
//! log of a run; it signs nothing and is no secret.

use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;

use agent_graph::hash::{hex, unhex};

use super::args::Args;

pub fn approver(a: &Args) -> Result<[u8; 32], String> {
    if let Some(key) = a.get("approver") {
        return unhex(key.as_bytes()).ok_or("--approver is a 64-digit hex key".into());
    }
    let at = PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".nonos/forge/approver");
    let said = |e: std::io::Error| format!("{}: {e}", at.display());
    if let Ok(text) = fs::read_to_string(&at) {
        let key = unhex(text.trim().as_bytes());
        return key.ok_or(format!("{} is not a 64-digit hex key", at.display()));
    }
    let mut key = [0u8; 32];
    let random = File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut key));
    random.map_err(|e| format!("/dev/urandom: {e}"))?;
    at.parent().map(fs::create_dir_all).transpose().map_err(said)?;
    fs::write(&at, hex(&key)).map_err(said)?;
    Ok(key)
}
