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
//! Writing a version 2 pack: whole objects, and deltas named by their
//! base's id.

extern crate alloc;

use alloc::vec::Vec;

use crate::object::ObjectKind;
use crate::oid::ObjectId;
use crate::sha1::Sha1;
use crate::zlib::compress;

use super::entry_header;

/// One entry of a pack being built.
pub enum PackEntry {
    /// An object stored whole.
    Whole(ObjectKind, Vec<u8>),
    /// An object stored as a delta (pack/delta) against the object `base`,
    /// which is in the same pack or, in a thin pack, already the receiver's.
    RefDelta { base: ObjectId, delta: Vec<u8> },
}

/// Build a pack holding `objects`, each stored whole.
///
/// The trailing SHA-1 covers everything before it, which is how the receiver
/// knows the stream arrived intact.
pub fn write_pack(objects: &[(ObjectKind, Vec<u8>)]) -> Vec<u8> {
    let mut out = head(objects.len());
    for (kind, content) in objects {
        entry_header::write(*kind, content.len(), &mut out);
        out.extend_from_slice(&compress(content));
    }
    trail(out)
}

/// Build a pack of `entries`, whole or as deltas. A REF_DELTA entry's size
/// is its delta's, and the base's id follows its header, as the format has
/// it.
pub fn write_pack_entries(entries: &[PackEntry]) -> Vec<u8> {
    let mut out = head(entries.len());
    for entry in entries {
        match entry {
            PackEntry::Whole(kind, content) => {
                entry_header::write(*kind, content.len(), &mut out);
                out.extend_from_slice(&compress(content));
            }
            PackEntry::RefDelta { base, delta } => {
                entry_header::write_ref_delta(delta.len(), &mut out);
                out.extend_from_slice(base.as_bytes());
                out.extend_from_slice(&compress(delta));
            }
        }
    }
    trail(out)
}

fn head(count: usize) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"PACK");
    out.extend_from_slice(&2u32.to_be_bytes());
    out.extend_from_slice(&(count as u32).to_be_bytes());
    out
}

fn trail(mut out: Vec<u8>) -> Vec<u8> {
    let trailer = Sha1::digest(&out);
    out.extend_from_slice(&trailer);
    out
}
