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

//! The pick lines of a rebase todo or done file, as git and this rebase
//! write them.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::oid::ObjectId;
use crate::storage::Storage;

use super::super::super::error::RepoError;
use super::DIR;

/// The picks of `rebase-merge/<name>`, each with the rest of its line,
/// which git status shows as written.
pub fn read_picks<S: Storage>(
    storage: &S,
    git_dir: &str,
    name: &str,
) -> Result<Vec<(ObjectId, String)>, RepoError> {
    let body =
        storage.read(&format!("{git_dir}/{DIR}/{name}")).map_err(|_| RepoError::RebaseState)?;
    let mut out = Vec::new();
    // Blank lines and comments are allowed in a git todo and skipped.
    for line in body.split(|b| *b == b'\n').filter(|l| !l.is_empty() && l[0] != b'#') {
        let rest = line.strip_prefix(b"pick ").ok_or(RepoError::RebaseState)?;
        let hex = rest.get(..40).ok_or(RepoError::RebaseState)?;
        if rest.len() > 40 && rest[40] != b' ' {
            return Err(RepoError::RebaseState);
        }
        let id = core::str::from_utf8(hex).ok().and_then(ObjectId::from_hex);
        let tail = String::from_utf8_lossy(rest.get(41..).unwrap_or_default()).into_owned();
        out.push((id.ok_or(RepoError::RebaseState)?, tail));
    }
    Ok(out)
}

pub(super) fn ids(picks: Vec<(ObjectId, String)>) -> Vec<ObjectId> {
    picks.into_iter().map(|(id, _)| id).collect()
}
