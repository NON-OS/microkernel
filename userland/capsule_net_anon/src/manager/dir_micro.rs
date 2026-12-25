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

//! Fetching the microdescriptors a consensus points at.

use alloc::vec::Vec;

use crate::crypto::sha256;
use crate::directory::microdesc::{parse, pieces};
use crate::trace;

use super::batch::{batch_at, batch_count, batch_entries};
use super::dir_job::{turn, Turn};
use super::relays::take;
use super::state::Manager;

pub(super) struct Batch {
    pub added: usize,
    pub last: bool,
}

/*
 * The accumulator is kept ordered by digest, and both the duplicate check and
 * the join search it rather than scan it. Five thousand against five thousand
 * is twenty five million comparisons, once per turn for the whole bootstrap.
 */

pub(super) fn gather_one(state: &mut Manager) -> Batch {
    let total = batch_count(&state.entries[..state.missing]);
    let Some((address, dir_port, path)) =
        batch_at(&state.entries[..state.missing], state.authority_cursor, state.dir.micro)
    else {
        return Batch { added: 0, last: true };
    };
    let body = match turn(state, address, dir_port, &path) {
        Turn::Busy => return Batch { added: 0, last: false },
        Turn::Got(body) => Some(body),
        Turn::Missed => None,
    };
    let last = state.dir.micro + 1 >= total;
    let asked = state.dir.micro;
    state.dir.micro += 1;
    let Some(body) = body else {
        return Batch { added: 0, last };
    };
    let mut got = Vec::new();
    for (from, to) in pieces(&body) {
        let piece = &body[from..to];
        let Ok(digest) = sha256(piece) else { continue };
        /* Only the digests this request asked for: an answer should contain
         * what was asked, not whatever any batch named. */
        let wanted = &state.entries[..state.missing];
        if !batch_entries(wanted, asked).iter().any(|e| e.microdesc_digest == digest) {
            continue;
        }
        if state.micro.binary_search_by(|(held, _)| held.cmp(&digest)).is_ok() {
            continue;
        }
        if let Some(micro) = parse(piece) {
            got.push((digest, micro));
        }
    }
    let added = take(&mut state.micro, got);
    trace::say_two(b"microdescs", added as u64, state.micro.len() as u64);
    Batch { added, last }
}
