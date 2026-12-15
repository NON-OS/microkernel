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

//! Each pool of reviews kept in one file beside the local listings, written
//! whole after each change, and read back once vfs has loaded its store:
//! the records in the wire form of market_proto, in the order kept. A
//! record refused on the way back is said on the log and left out.
//!
//! No failure wipes the reviews of earlier boots. A file that is there but
//! cannot be read is asked for again, never taken as absent. Nothing is
//! written until the file was read or found absent. A write goes to a side
//! file first and takes the place of the file in one rename, so a failed
//! write leaves the file as it was. A file that does not read as reviews is
//! set aside whole before anything is written over it.

use alloc::vec::Vec;

use nonos_market_proto::{parse_reviews, reviews_body};

use super::book::NotPut;
use super::disk::{read_whole, write};
use super::files::File;
use super::pool::Pool;
use super::vfs_disk::Vfs;
use crate::boot_index::say;

/// Write the pool whole to its file; false when it is not on the disk.
pub fn save<P: Pool>(pool: &P, f: &File) -> bool {
    if !pool.loaded() {
        return false;
    }
    let Some(body) = reviews_body(&pool.records()) else {
        say(&[b"[MARKET] ", f.what, b" did not fit their file; kept this boot only\n"].concat());
        return false;
    };
    match write(&mut Vfs::here(), f.path, f.side, &body) {
        Ok(()) => true,
        Err(why) => {
            let said = [b"[MARKET] ", f.what, b" were not written to disk: ", why.as_bytes()];
            say(&[&said.concat()[..], b"\n"].concat());
            false
        }
    }
}

/// False until the file is read or known absent, so the caller asks again.
/// The caller has seen vfs load its store.
pub fn restore<P: Pool>(pool: &mut P, f: &File) -> bool {
    let Some(raw) = read_whole(&mut Vfs::here(), f.path, f.max) else { return false };
    let (records, aside) = match parse_reviews(&raw) {
        Some(r) if raw.len() <= f.max => (r, false),
        _ if raw.is_empty() => (Vec::new(), false),
        _ => match write(&mut Vfs::here(), f.aside, f.side, &raw) {
            Ok(()) => {
                say(&[b"[MARKET] the file of ", f.what, b" is not whole; it was set aside\n"]
                    .concat());
                (Vec::new(), true)
            }
            // Never written over: what this boot took stays in memory.
            Err(_) => return true,
        },
    };
    for why in pool.reload(&records) {
        let said: &[u8] = match why {
            NotPut::Refused(r) => r.said().as_bytes(),
            NotPut::Held => b"another review of its key and app is kept",
            NotPut::Unlisted => b"its app is not listed",
            NotPut::Foreign => b"it was not written by the review key of this machine",
        };
        say(&[b"[MARKET] one of ", f.what, b" was refused: ", said, b"\n"].concat());
    }
    // Written when what is held is not the file, record for record: reviews
    // that came early, records refused, or a file set aside.
    if aside || pool.records() != records {
        let _ = save(pool, f);
    }
    true
}
