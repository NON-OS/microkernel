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

//! The pack a push sends, with deltas.
//!
//! Each tree and blob is offered as a delta against the object at the same
//! path in its commit's parent: the change a commit makes is usually small
//! against what was there. A base inside the pack must be decided before
//! the object that uses it (objects are decided oldest first, and only a
//! base already decided counts), so no two objects can ever be each other's
//! base. A base outside the pack is one the receiver already holds (it is
//! under an edge commit's tree), which makes the pack thin; a receiver that
//! advertises `no-thin` is sent such objects whole.

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::odb::read_object;
use crate::oid::ObjectId;
use crate::pack::{encode_delta, write_pack_entries, PackEntry};
use crate::storage::Storage;

use super::super::error::RepoError;
use super::objects::outgoing;
use super::tree_walk::Outgoing;

/// Most deltas a chain may hold, git's default `pack.depth`.
const MAX_DEPTH: u8 = 50;
/// Objects larger than this, or with a base larger than this, go whole:
/// the encoder's index and time grow with the base.
const DELTA_MAX: usize = 16 << 20;
/// Below this a delta's header and base id cost about what it saves.
const DELTA_MIN: usize = 64;

/// The pack that gives the receiver `head`, given its advertised tips in
/// `have`; `thin` when it accepts deltas against objects it holds.
pub fn pack_to_send<S: Storage>(
    storage: &S,
    git_dir: &str,
    head: &ObjectId,
    have: &[ObjectId],
    thin: bool,
) -> Result<Vec<u8>, RepoError> {
    let objects = outgoing(storage, git_dir, head, have)?;
    let at: BTreeMap<ObjectId, usize> =
        objects.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
    let mut depth: Vec<Option<u8>> = alloc::vec![None; objects.len()];
    let mut entries: Vec<Option<PackEntry>> = (0..objects.len()).map(|_| None).collect();
    for i in (0..objects.len()).rev() {
        let o = &objects[i];
        let delta = o
            .base
            .filter(|_| (DELTA_MIN..=DELTA_MAX).contains(&o.content.len()))
            .and_then(|b| delta_for(storage, git_dir, o, &b, &objects, &at, &depth, thin));
        entries[i] = Some(match delta {
            Some((d, base, link)) => {
                depth[i] = Some(link);
                PackEntry::RefDelta { base, delta: d }
            }
            None => {
                depth[i] = Some(0);
                PackEntry::Whole(o.kind, o.content.clone())
            }
        });
    }
    let entries: Vec<PackEntry> = entries.into_iter().flatten().collect();
    Ok(write_pack_entries(&entries))
}

/// A delta for `o` against `base` that halves it at least, with the base
/// and the chain length it makes; None to send `o` whole.
#[allow(clippy::too_many_arguments)]
fn delta_for<S: Storage>(
    storage: &S,
    git_dir: &str,
    o: &Outgoing,
    base: &ObjectId,
    objects: &[Outgoing],
    at: &BTreeMap<ObjectId, usize>,
    depth: &[Option<u8>],
    thin: bool,
) -> Option<(Vec<u8>, ObjectId, u8)> {
    if *base == o.id {
        return None;
    }
    // git's own bound: a delta must save at least half, less the base id.
    let max = (o.content.len() / 2).checked_sub(20)?;
    match at.get(base) {
        Some(&j) => {
            // Decided already (a base not yet decided has no depth, which
            // is what keeps two objects from being each other's base), and
            // the chain has room.
            let link = depth[j]?.checked_add(1).filter(|d| *d <= MAX_DEPTH)?;
            let b = &objects[j];
            if b.kind != o.kind || b.content.len() > DELTA_MAX {
                return None;
            }
            encode_delta(&b.content, &o.content, max).map(|d| (d, *base, link))
        }
        None if thin => {
            let (kind, content) = read_object(storage, git_dir, base).ok()?;
            if kind != o.kind || content.len() > DELTA_MAX {
                return None;
            }
            encode_delta(&content, &o.content, max).map(|d| (d, *base, 1))
        }
        None => None,
    }
}
