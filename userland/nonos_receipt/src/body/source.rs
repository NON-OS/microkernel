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
//! Link 2, source: the tree hash and the commit it was taken at. The vcs
//! byte fixes the length of the commit: none 0, git SHA-1 20, git SHA-256 32.

use alloc::vec::Vec;

use crate::error::{Error, Place};
use crate::link::Link;
use crate::read::Reader;
use crate::write::Writer;

const AT: Place = Place::Link(Link::Source);

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Commit {
    None,
    GitSha1([u8; 20]),
    GitSha256([u8; 32]),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Source {
    pub tree_hash: [u8; 32],
    pub commit: Commit,
}

fn commit(vcs: u8, bytes: Vec<u8>) -> Result<Commit, Error> {
    let len = bytes.len();
    match (vcs, bytes.len()) {
        (0, 0) => Ok(Commit::None),
        (1, 20) => bytes.try_into().map(Commit::GitSha1).map_err(|_| Error::CommitLength(len)),
        (2, 32) => bytes.try_into().map(Commit::GitSha256).map_err(|_| Error::CommitLength(len)),
        (0..=2, _) => Err(Error::CommitLength(len)),
        (value, _) => Err(Error::Closed { at: AT, field: "vcs", value }),
    }
}

impl Source {
    pub fn read(r: &mut Reader<'_>) -> Result<Source, Error> {
        let tree_hash = r.fixed("tree_hash")?;
        let vcs = r.u8("vcs")?;
        if vcs > 2 {
            return Err(Error::Closed { at: AT, field: "vcs", value: vcs });
        }
        let bytes = r.bytes(32, "commit")?;
        Ok(Source { tree_hash, commit: commit(vcs, bytes)? })
    }

    pub fn write(&self, w: &mut Writer) -> Result<(), Error> {
        w.put(&self.tree_hash);
        let (vcs, bytes): (u8, &[u8]) = match &self.commit {
            Commit::None => (0, &[]),
            Commit::GitSha1(c) => (1, c),
            Commit::GitSha256(c) => (2, c),
        };
        w.u8(vcs);
        w.bytes(bytes, 32, "commit")
    }
}
