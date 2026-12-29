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
//! Putting a package's files into the store, under the Linux root.
//! A package's pack built and put in the store, with the trailer this
//! machine mints over its index. A package past one pack is laid down in
//! several (nonos_linux_pack split.rs), one built at a time, so no more of
//! it is held than one part beside the package itself; the record naming
//! them all goes in after the last, and until then none is served. What
//! fails says why, and leaves nothing of the new pack behind.

use alloc::vec::Vec;

use nonos_libc::mk_local_verify;
use nonos_linux_pack::parts::{encode, Part};
use nonos_linux_pack::split::split;
use nonos_linux_pack::{build, Index, Source, HEADER_LEN};

use super::super::record::vouch::mint;
use super::super::Why;
use super::admit::{admitted, Unadmitted};
use super::land_said::{landed, landed_parts, names, refused, say};
use crate::linux::file::family::chosen;
use crate::linux::file::pack::{drop_parts, put, put_part, put_parts_record, remove, Held};

/// A run loads a pack under the trailer minted for a process holding no
/// capabilities (file/store/pack/load.rs).
const RUN_CAPS: u64 = 0;

/// The first bytes of the BLAKE3 of a whole file, which its pieces name.
fn whole_id(bytes: &[u8]) -> [u8; 16] {
    let mut out = [0u8; 16];
    out.copy_from_slice(&blake3::hash(bytes).as_bytes()[..16]);
    out
}

pub(super) fn land(name: &str, sources: Vec<Source>) -> Result<(), Why> {
    let files = sources.len();
    let mut parts = split(sources, whole_id).map_err(|why| refused(name, why))?;
    if parts.len() > 1 {
        return land_parts(name, files, parts);
    }
    let bytes = build(parts.remove(0)).map_err(|why| refused(name, why))?;
    let (head, trailer) = vouched(name, &bytes)?;
    let before = names();
    // What was laid down in parts before goes, so the one pack is never
    // served beside them.
    drop_parts(chosen(), name).map_err(|why| unheld(name, why, 0))?;
    match put(chosen(), name, &bytes, head, &trailer) {
        Ok(()) => {
            landed(name, files, bytes.len(), before);
            Ok(())
        }
        Err(why) => Err(unheld(name, why, bytes.len())),
    }
}

/// Where the index of the pack `bytes` ends, and the trailer minted over it
/// that a run would load it under.
fn vouched(name: &str, bytes: &[u8]) -> Result<(usize, Vec<u8>), Why> {
    let head = Index::data_start(&bytes[..HEADER_LEN], bytes.len()).map_err(|_| Why::PACKAGE)?;
    let serves = |index: &[u8], trailer: &[u8]| mk_local_verify(index, RUN_CAPS, trailer);
    let trailer = admitted(&bytes[..head], mint, serves).map_err(|not| {
        say(name, not.why());
        match not {
            Unadmitted::NoMint => Why::PARTIAL,
            Unadmitted::NotRun => Why::NOT_RUN,
        }
    })?;
    Ok((head, trailer))
}

/// The parts of `name` in, each built, vouched and put before the next is
/// built, then the record naming them all. What was there of the package
/// before goes first, so a stop half way serves nothing of it and the next
/// try starts clean.
fn land_parts(name: &str, files: usize, parts: Vec<Vec<Source>>) -> Result<(), Why> {
    let before = names();
    remove(chosen(), name).map_err(|why| unheld(name, why, 0))?;
    let (count, mut named, mut total) = (parts.len(), Vec::with_capacity(parts.len()), 0usize);
    // Any part that does not go in takes the parts before it out with it.
    let undone = |why: Why| {
        let _ = remove(chosen(), name);
        why
    };
    for (i, part) in parts.into_iter().enumerate() {
        let bytes = build(part).map_err(|why| undone(refused(name, why)))?;
        let (head, trailer) = vouched(name, &bytes).map_err(undone)?;
        put_part(chosen(), name, i + 1, &bytes, head, &trailer)
            .map_err(|why| undone(unheld(name, why, bytes.len())))?;
        named.push(Part {
            digest: *blake3::hash(&bytes[..head]).as_bytes(),
            len: bytes.len() as u64,
        });
        total += bytes.len();
    }
    let record = encode(name.as_bytes(), &named).ok_or(Why::PACKAGE).map_err(undone)?;
    let Some(trailer) = mint(&record) else {
        let _ = remove(chosen(), name);
        say(name, Unadmitted::NoMint.why());
        return Err(Why::PARTIAL);
    };
    put_parts_record(chosen(), name, &record, &trailer)
        .map_err(|why| undone(unheld(name, why, 0)))?;
    landed_parts(name, files, count, total, before);
    Ok(())
}

/// Why the store did not take a pack of `len` bytes of `name`, said, and
/// what of the package it took taken out again.
fn unheld(name: &str, why: Held, len: usize) -> Why {
    match why {
        Held::InUse => {
            say(name, "a running app holds it open; close the app to update it");
            Why::IN_USE
        }
        Held::Unwritten => {
            let _ = remove(chosen(), name);
            say(name, "the store would not take its pack");
            Why::PARTIAL
        }
        Held::Full => {
            let _ = remove(chosen(), name);
            let mib = len.div_ceil(1 << 20);
            say(name, &alloc::format!("the store has no room for its pack of {mib} MiB"));
            Why::PARTIAL
        }
    }
}
