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

//! `OP_WRITE_REVIEW`: a review the person wrote on this machine. Taken only
//! from the desktop shell, which shows the person the stars and the words
//! in its own prompt and sends them once they click; from any other sender
//! it is refused with `E_PERM`, and on a boot that keeps nothing with
//! `E_ROFS`, since the review key lives on the disk. Whether the app is installed is the
//! kernel answer to the store, which holds `AppInstall` and opens a draft
//! only for an app installed here; the market holds no right to ask, and a
//! call it makes without one ends it. The market names the release an
//! install of the app takes, signs the review with the review key of this
//! machine and keeps it in the space of the reviews written here.

use nonos_libc::mk_keeping;
use nonos_libc::slice::service::service_lookup_into;
use nonos_market_proto::{parse_write_review, REVIEW_WRITER};

use crate::clock::now_ms;
use crate::protocol::{Request, E_INVAL, E_IO, E_MSGSIZE, E_NODATA, E_ROFS, E_STALE};
use crate::reviews::MINE;
use crate::reviews::{from_only, save, time_after, written, NotMine, NotWritten, Pool, Reviews};
use crate::server::error::reply_status;
use crate::store::Store;

fn shell_pid() -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(REVIEW_WRITER, Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0).then_some(pid)
}

pub(crate) fn handle(
    store: &Store,
    reviews: &mut Reviews,
    sender: u32,
    body: &[u8],
    req: &Request,
    tx: &mut [u8],
) {
    let status = match from_only(sender, shell_pid()) {
        Ok(()) => write(store, reviews, body),
        Err(no) => no,
    };
    reply_status(tx, req, status);
}

fn write(store: &Store, reviews: &mut Reviews, body: &[u8]) -> i32 {
    let Some((listing, stars, text)) = parse_write_review(body) else { return E_INVAL };
    // The review key lives on the disk; a boot that keeps nothing makes none.
    if !mk_keeping() {
        return E_ROFS;
    }
    let Some(package) = store.default_package(listing) else { return E_NODATA };
    // Nothing is written before the reviews kept here are read back.
    if !reviews.mine.loaded() {
        return E_STALE;
    }
    let before = reviews.mine.of(listing).map(|k| (k.review.written_at, k.bytes.clone()));
    let Some(kp) = reviews.key() else { return E_STALE };
    let now = now_ms() / 1000;
    if now == 0 {
        return E_STALE;
    }
    let at = time_after(now, before.as_ref().map(|(was, _)| *was));
    let record = match written(kp, (listing, package), stars, text, at) {
        Ok(r) => r,
        Err(NotWritten::NoClock) => return E_STALE,
        Err(NotWritten::Refused(_)) => return E_INVAL,
    };
    match reviews.mine.put(&record) {
        Ok(()) if save(&reviews.mine, &MINE) => 0,
        Ok(()) => {
            reviews.mine.put_back(listing, before.as_ref().map(|(_, b)| &b[..]));
            E_IO
        }
        Err(NotMine::Full) => E_MSGSIZE,
        Err(NotMine::NotPut(_)) => E_INVAL,
    }
}
