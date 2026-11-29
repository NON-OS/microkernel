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

//! A branch against the upstream `branch.<name>.remote` and
//! `branch.<name>.merge` name, as git status counts it.

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::config::config_entries as entries;
use crate::object::ObjectKind;
use crate::odb::{contains_object, read_object};
use crate::oid::ObjectId;
use crate::refs::resolve_rev;
use crate::storage::Storage;

use super::super::error::RepoError;
use super::super::fetch::read_shallow;
use super::Tracking;

/// The upstream of `branch` at `head` and the commits each side has
/// alone, or None when the branch has no upstream configured (or a config
/// that does not parse: git status then fails, this shows no tracking).
/// The upstream of a remote is taken as `refs/remotes/<remote>/<branch>`,
/// the default fetch refspec's mapping.
pub(super) fn tracking<S: Storage>(
    storage: &S,
    git_dir: &str,
    branch: &str,
    head: &ObjectId,
) -> Result<Option<Tracking>, RepoError> {
    let Ok(raw) = storage.read(&format!("{git_dir}/config")) else { return Ok(None) };
    let Ok(text) = core::str::from_utf8(&raw) else { return Ok(None) };
    let Ok(all) = entries(text) else { return Ok(None) };
    let value = |key: &str| {
        all.iter()
            .rev()
            .find(|e| {
                e.section.eq_ignore_ascii_case("branch")
                    && e.subsection.as_deref() == Some(branch)
                    && e.key.eq_ignore_ascii_case(key)
            })
            .and_then(|e| e.value.clone())
    };
    let (Some(remote), Some(merge)) = (value("remote"), value("merge")) else { return Ok(None) };
    let Some(short) = merge.strip_prefix("refs/heads/") else { return Ok(None) };
    let (name, rev) = match remote.as_str() {
        "." => (String::from(short), format!("heads/{short}")),
        r => (format!("{r}/{short}"), format!("remotes/{r}/{short}")),
    };
    let Some(upstream) = resolve_rev(storage, git_dir, &rev) else {
        return Ok(Some(Tracking { name, counts: None }));
    };
    let ours = ancestors(storage, git_dir, head)?;
    let theirs = ancestors(storage, git_dir, &upstream)?;
    let ahead = ours.difference(&theirs).count();
    let behind = theirs.difference(&ours).count();
    Ok(Some(Tracking { name, counts: Some((ahead, behind)) }))
}

/// `tip` and every commit behind it that is here, stopping at shallow
/// commits.
fn ancestors<S: Storage>(
    storage: &S,
    git_dir: &str,
    tip: &ObjectId,
) -> Result<BTreeSet<ObjectId>, RepoError> {
    let shallow = read_shallow(storage, git_dir)?;
    let mut seen = BTreeSet::new();
    let mut queue: Vec<ObjectId> = Vec::from([*tip]);
    while let Some(id) = queue.pop() {
        if !seen.insert(id) {
            continue;
        }
        let (kind, body) = read_object(storage, git_dir, &id)?;
        if kind != ObjectKind::Commit {
            return Err(RepoError::WrongKind);
        }
        if shallow.contains(&id) {
            continue;
        }
        for parent in crate::commit::parse(&body)?.parents {
            if contains_object(storage, git_dir, &parent) {
                queue.push(parent);
            }
        }
    }
    Ok(seen)
}
