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
//! The sources `nonos dev build` sends its run: every file in the app
//! folder but out/ and target/ (nonos_dev::is_source), by its path there, in
//! name order, 1 MiB in all at most, as one archive (nonos_dev::tar).

use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{list_paths, read_file};
use nonos_dev::{is_source, over, tar, SOURCES_MAX, TREE_DOMAIN};

use super::super::fs::{abspath, pid};
use crate::term::state::State;

/// The sources of the app as one archive, and their tree hash for the receipt
/// (nonos_dev::over), or the line saying why not.
pub(super) fn archive(state: &mut State, name: &str) -> Result<(Vec<u8>, [u8; 32]), String> {
    let files = sources(state, name)?;
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (p.as_str(), b.as_slice())).collect();
    let unnamed =
        || alloc::format!("nonos dev build: a file in {name}/ has a name an archive cannot carry");
    let tree = over(TREE_DOMAIN, &refs).ok_or_else(unnamed)?;
    Ok((tar(&refs).map_err(|_| unnamed())?, tree))
}

/// Every source in the folder of the app, by its path there, in name order.
fn sources(state: &mut State, name: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let owner = pid(state);
    let mut prefix = abspath(state, name.as_bytes());
    prefix.push(b'/');
    let listed = list_paths(owner, &prefix)
        .map_err(|_| alloc::format!("nonos dev build: {name}/ cannot be listed"))?;
    let (mut out, mut total) = (Vec::new(), 0);
    for full in listed {
        let Some(rel) = full.strip_prefix(core::str::from_utf8(&prefix).unwrap_or("")) else {
            continue;
        };
        if rel.ends_with('/') || !is_source(rel) {
            continue;
        }
        let bytes = read_file(owner, full.as_bytes(), SOURCES_MAX as u32 + 1)
            .map_err(|_| alloc::format!("nonos dev build: {name}/{rel} cannot be read"))?;
        total += bytes.len();
        if total > SOURCES_MAX {
            return Err(alloc::format!(
                "nonos dev build: {name}/ holds more than a build is given (1 MiB)"
            ));
        }
        out.push((String::from(rel), bytes));
    }
    out.sort();
    Ok(out)
}
