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
//! Fetching one branch of a remote into an existing repository.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::odb::{contains_object, store_pack_files};
use crate::oid::ObjectId;
use crate::refs::{ref_tips, update_remote_ref};
use crate::repo::{check_commits, next_shallow, read_shallow, write_shallow};
use crate::storage::Storage;
use crate::transport::Transport;
use crate::wire::{fetch_request, FetchAsk, DEEPEN_ALL, MAX_HAVES};

use super::discover::{discover_with_caps, UPLOAD_PACK};
use super::fetch_error::FetchError;
use super::fetch_reply::read_fetch_reply;

/// How much history a fetch brings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Depth {
    /// What is missing, down to where this repository's history is cut.
    Keep,
    /// Everything: a shallow repository becomes a whole one.
    Full,
    /// `n` commits from the branch tip.
    Cut(u32),
}

/// What a fetch did.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fetched {
    /// The branch tip on the remote, now the remote-tracking ref.
    pub tip: ObjectId,
    /// Objects in the pack the remote sent; zero when nothing was asked.
    pub objects: usize,
    /// New commits walked and checked.
    pub commits: usize,
}

/// Fetch `branch` of `remote` and point `refs/remotes/<remote>/<branch>`
/// at its tip.
///
/// One round: the wants, this repository's shallow edge, the tips of its
/// refs as haves, `done`. The pack is stored only once read whole, and the
/// remote-tracking ref moves only after the new commits are checked, so a
/// fetch that fails part way leaves the refs where they were.
pub fn fetch_branch<T: Transport, S: Storage>(
    transport: &mut T,
    storage: &mut S,
    git_dir: &str,
    remote: &str,
    branch: &str,
    depth: Depth,
) -> Result<Fetched, FetchError> {
    let (refs, caps) = discover_with_caps(transport, UPLOAD_PACK)?;
    let full: String = format!("refs/heads/{branch}");
    let tip = refs.iter().find(|r| r.name == full).ok_or(FetchError::NoSuchBranch)?.id;
    let shallow = read_shallow(storage, git_dir)?;
    let deepen = match depth {
        Depth::Keep => None,
        Depth::Full if shallow.is_empty() => None,
        Depth::Full => Some(DEEPEN_ALL),
        Depth::Cut(0) => return Err(FetchError::Unsupported),
        Depth::Cut(n) => Some(n),
    };
    if deepen.is_none() && contains_object(storage, git_dir, &tip) {
        update_remote_ref(storage, git_dir, remote, branch, &tip)
            .map_err(|e| FetchError::Repo(e.into()))?;
        return Ok(Fetched { tip, objects: 0, commits: 0 });
    }
    let haves: Vec<ObjectId> = ref_tips(storage, git_dir)
        .into_iter()
        .filter(|id| contains_object(storage, git_dir, id))
        .take(MAX_HAVES)
        .collect();
    let ask = FetchAsk { wants: &[tip], haves: &haves, shallow: &shallow, deepen };
    let body = fetch_request(&ask, &caps).ok_or(FetchError::Unsupported)?;
    let mut path = String::from("/");
    path.push_str(UPLOAD_PACK);
    let response = transport.post(&path, "application/x-git-upload-pack-request", &body)?;
    let reply = read_fetch_reply(&response, deepen.is_some())?;
    let objects = pack_count(reply.pack).ok_or(FetchError::Incomplete)?;
    if objects > 0 {
        store_pack_files(storage, git_dir, reply.pack).map_err(|e| FetchError::Repo(e.into()))?;
    }
    if !contains_object(storage, git_dir, &tip) {
        return Err(FetchError::Incomplete);
    }
    let edge = next_shallow(&shallow, &reply.shallow, &reply.unshallow);
    // The walk stops at what was here before this pack, unless the fetch
    // filled in history below it, in which case it walks down to the new edge.
    let known: &[ObjectId] = if reply.unshallow.is_empty() { &haves } else { &[] };
    let commits = check_commits(storage, git_dir, &tip, known, &edge).map_err(|e| match e {
        crate::repo::RepoError::Odb(_) | crate::repo::RepoError::WrongKind => {
            FetchError::Incomplete
        }
        other => FetchError::Repo(other),
    })?;
    write_shallow(storage, git_dir, &edge)?;
    update_remote_ref(storage, git_dir, remote, branch, &tip)
        .map_err(|e| FetchError::Repo(e.into()))?;
    Ok(Fetched { tip, objects, commits })
}

/// The object count from a pack's header, or None when it has none.
fn pack_count(pack: &[u8]) -> Option<usize> {
    let count = pack.get(8..12)?;
    Some(u32::from_be_bytes([count[0], count[1], count[2], count[3]]) as usize)
}
