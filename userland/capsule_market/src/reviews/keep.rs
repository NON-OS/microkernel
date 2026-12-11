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

//! The reviews kept in one file beside the local listings, written whole
//! after each change, and read back once vfs has loaded its store: the
//! wire form of a reviews answer (market_proto), in the order they arrived.
//! A record refused on the way back is said on the log and left out.
//!
//! No failure wipes the reviews of earlier boots. A file that is there but
//! cannot be read is asked for again, never taken as absent. Nothing is
//! written until the file was read or found absent. A write goes to a side
//! file first and takes the place of the file in one rename, so a failed
//! write leaves the file as it was. A file that does not read as reviews is
//! set aside whole before anything is written over it.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;
use nonos_market_proto::{parse_reviews, reviews_body};
use nonos_review::MAX_LEN;

use super::book::{Book, NotPut, TOTAL};
use crate::boot_index::say;

const DIR: &[u8] = b"/nonos/marketplace/local";
pub const FILE: &[u8] = b"/nonos/marketplace/local/reviews.nrvs";
const SIDE: &[u8] = b"/nonos/marketplace/local/reviews.nrvs.new";
const ASIDE: &[u8] = b"/nonos/marketplace/local/reviews.nrvs.bad";
/// The count, and each record with its length, at the most kept.
const FILE_MAX: usize = 2 + TOTAL * (2 + MAX_LEN);

pub fn save(book: &Book) {
    if !book.loaded() {
        return;
    }
    let Some(body) = reviews_body(&book.records()) else {
        return say(b"[MARKET] the reviews did not fit their file; kept this boot only\n");
    };
    if let Err(why) = write(FILE, &body) {
        say(&[b"[MARKET] the reviews were not written to disk: ", why.as_bytes(), b"\n"].concat());
    }
}

/// `data` in place of `path`, or `path` as it was.
fn write(path: &[u8], data: &[u8]) -> Result<(), &'static str> {
    let pid = mk_getpid();
    let _ = vfs::mkdir(pid, DIR);
    let _ = vfs::unlink(pid, SIDE);
    vfs::write_file(pid, SIDE, data)?;
    vfs::rename(pid, SIDE, path)?;
    vfs::persist(pid, path)
}

/// False until the file is read or known absent, so the caller asks again.
pub fn restore(book: &mut Book) -> bool {
    if vfs::store_settled() != Ok(true) {
        return false;
    }
    let pid = mk_getpid();
    let raw = match vfs::lookup(pid, FILE) {
        Err(_) => return false,
        Ok(None) => Vec::new(),
        Ok(Some(_)) => {
            // One byte past the cap, so a longer file is refused, never cut.
            let cap = u32::try_from(FILE_MAX).map_or(u32::MAX, |c| c.saturating_add(1));
            let Ok(raw) = vfs::read_file(pid, FILE, cap) else { return false };
            raw
        }
    };
    let (records, aside) = match parse_reviews(&raw) {
        Some(r) if raw.len() <= FILE_MAX => (r, false),
        _ if raw.is_empty() => (Vec::new(), false),
        _ => match write(ASIDE, &raw) {
            Ok(()) => {
                say(b"[MARKET] the kept reviews file is not whole; it was set aside\n");
                (Vec::new(), true)
            }
            // Never written over: the reviews of this boot stay in memory.
            Err(_) => return true,
        },
    };
    let refused = book.reload(&records);
    for why in &refused {
        let said: &[u8] = match why {
            NotPut::Refused(r) => r.said().as_bytes(),
            NotPut::Held => b"its key has a later review of that app",
            NotPut::Unlisted => b"its app is not listed",
        };
        say(&[b"[MARKET] a kept review was refused: ", said, b"\n"].concat());
    }
    // Written when what is held is not the file, record for record: reviews
    // that came early, records refused, or a file set aside.
    if aside || book.records() != records {
        save(book);
    }
    true
}
