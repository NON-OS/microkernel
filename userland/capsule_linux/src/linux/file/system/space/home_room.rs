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

//! `room` for the home: its bytes and names quota and the all-homes total, with copies
//! counted; a full home is ENOSPC, told to the person once a run.

/*
 * The home of the family held to its quota (declared::HOME, HOME_NAMES, or
 * what home_size.rs chose for its listing) and every home to theirs
 * together (declared::HOMES, or the share of the store homes_for gives), and the
 * person told, once a run, when it is full.
 */

use core::sync::atomic::{AtomicBool, Ordering};

use super::super::super::private;
use super::home_size::{home_bytes, home_names, homes};
use super::quota::{home_allows_in, Kept};
use super::used::{copies, under};

static TOLD: AtomicBool = AtomicBool::new(false);

/* `whole` as used::room: `more` is in the copies already, or is added. */
pub(super) fn room(home: &[u8], more: Kept, whole: bool) -> Result<(), i64> {
    let now = copies(under(home)?);
    let all = copies(under(private::HOMES)?).bytes;
    let most = Kept { bytes: home_bytes(), names: home_names() };
    let every = (all, all.saturating_add(more.bytes));
    let refused = match whole {
        true => home_allows_in(more, now, (0, all), most, homes()),
        false => home_allows_in(now, now.plus(more), every, most, homes()),
    };
    if refused.is_err() && !TOLD.swap(true, Ordering::Relaxed) {
        let line = alloc::format!(
            "linux: the home of this app is full ({} MiB, {} names, {} MiB for every home). \
             Remove files from it, or uninstall the app to erase it.\n",
            most.bytes >> 20,
            most.names,
            homes() >> 20
        );
        crate::linux::say::say(line.as_bytes());
    }
    refused
}
