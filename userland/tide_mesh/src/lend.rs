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

//! What the owner of a backup says to the peer that keeps it. The backup
//! goes in parts of the kind `KEEP`, the last one `KEEP_END`, each the
//! length of the name, the name, then the backup; the peer answers
//! `KEPT` with the SHA-256 of what it now keeps, or with nothing when it
//! has no room. `ASK` names a backup, and the peer gives it back in parts
//! of the kind `GIVE`, the last one `GIVE_END`, empty when it keeps none.

use alloc::vec::Vec;

use nonos_hash::sha256;

use crate::backup::named;
use crate::carry::{parts, Gather};
use crate::link::Seen;
use crate::pair::Pair;
use crate::MeshError;

/// The kinds of the frames of a backup.
pub const KEEP: u8 = 0x30;
pub const KEEP_END: u8 = 0x31;
pub const KEPT: u8 = 0x32;
pub const ASK: u8 = 0x33;
pub const GIVE: u8 = 0x34;
pub const GIVE_END: u8 = 0x35;

/// The frames that leave the sealed `backup` named `name` with the peer.
pub fn lend(pair: &mut Pair, name: &[u8], backup: &[u8]) -> Result<Vec<Vec<u8>>, MeshError> {
    parts(pair, (KEEP, KEEP_END), &[&named(name)?, backup].concat())
}

/// Whether the answer `frame` says the peer keeps `backup` as it was sent.
pub fn kept(pair: &mut Pair, seen: &Seen, frame: &[u8], backup: &[u8]) -> Result<(), MeshError> {
    match pair.open(seen, frame)? {
        (KEPT, sum) if sum.is_empty() => Err(MeshError::Full),
        (KEPT, sum) if sum == sha256(backup) => Ok(()),
        _ => Err(MeshError::Damaged),
    }
}

/// The frame that asks the peer for the backup named `name`.
pub fn ask(pair: &mut Pair, name: &[u8]) -> Result<Vec<u8>, MeshError> {
    pair.seal(ASK, &named(name)?)
}

/// Gathers the backup the peer gives back, for `open_backup`.
pub fn given() -> Gather {
    Gather::of((GIVE, GIVE_END))
}
