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

//! The backups a machine keeps for its pair: whole once their last part
//! is in, each under its name, a later one in place of the one before,
//! and no more bytes of names and backups than the room it was given. A
//! frame out of its place drops the backup it was part of.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use nonos_hash::sha256;

use crate::backup::NAME;
use crate::carry::{parts, MOST};
use crate::lend::{ASK, GIVE, GIVE_END, KEEP, KEEP_END, KEPT};
use crate::link::Seen;
use crate::pair::Pair;
use crate::MeshError;

pub struct Shelf {
    room: usize,
    kept: BTreeMap<Vec<u8>, Vec<u8>>,
    got: Vec<u8>,
}

impl Shelf {
    /// A shelf that keeps up to `room` bytes of names and backups.
    pub fn new(room: usize) -> Shelf {
        Shelf { room, kept: BTreeMap::new(), got: Vec::new() }
    }

    /// The bytes of names and backups kept.
    pub fn held(&self) -> usize {
        self.kept.iter().map(|(name, backup)| name.len() + backup.len()).sum()
    }

    /// The backup kept under `name`, as the peer sent it.
    pub fn get(&self, name: &[u8]) -> Option<&[u8]> {
        self.kept.get(name).map(Vec::as_slice)
    }

    /// Takes the next frame of the owner; the frames that answer it.
    pub fn hear(
        &mut self,
        pair: &mut Pair,
        seen: &Seen,
        frame: &[u8],
    ) -> Result<Vec<Vec<u8>>, MeshError> {
        let (kind, body) = pair.open(seen, frame)?;
        match kind {
            KEEP | KEEP_END if self.got.len() + body.len() <= MOST => {
                self.got.extend_from_slice(&body);
                if kind == KEEP {
                    return Ok(Vec::new());
                }
                let whole = core::mem::take(&mut self.got);
                let (name, backup) = split(&whole).ok_or(MeshError::Damaged)?;
                let sum = self.put(name, backup);
                Ok(Vec::from([pair.seal(KEPT, &sum)?]))
            }
            ASK if self.got.is_empty() => {
                let (name, rest) = split(&body).ok_or(MeshError::Damaged)?;
                if !rest.is_empty() {
                    return Err(MeshError::Damaged);
                }
                parts(pair, (GIVE, GIVE_END), self.get(name).unwrap_or(&[]))
            }
            _ => {
                self.got = Vec::new();
                Err(MeshError::Damaged)
            }
        }
    }

    /// Keeps `backup` under `name` if there is room: its SHA-256, or
    /// nothing.
    fn put(&mut self, name: &[u8], backup: &[u8]) -> Vec<u8> {
        let before = self.get(name).map_or(0, |b| name.len() + b.len());
        if self.held() - before + name.len() + backup.len() > self.room {
            return Vec::new();
        }
        self.kept.insert(name.to_vec(), backup.to_vec());
        sha256(backup).to_vec()
    }
}

/// A name and what follows it, the name one to `NAME` bytes long.
fn split(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let (len, rest) = bytes.split_first()?;
    let len = usize::from(*len);
    (1..=NAME).contains(&len).then_some(())?;
    rest.split_at_checked(len)
}
