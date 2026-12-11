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

//! The rules of the watch table, one test each, on the source of the capsule.
//! The helpers here hold the table as net.sockets does.

use crate::sockets::SocketKey;
use crate::watch::doorbell::MAX_ENTRIES;
use crate::watch::table::{self, Ready};

mod arm;
mod rise;
mod table_bounds;
mod wire;

/// As net.sockets holds it: one watch per socket its table can hold.
const WATCH_CAP: usize = crate::bounds::TABLE_CAP;

type Watches = table::Watches<SocketKey, WATCH_CAP>;

const TID: u32 = 900;

fn key(handle: u32) -> SocketKey {
    SocketKey { pid: 40, handle }
}

fn take_all(w: &mut Watches, tid: u32) -> Vec<Ready> {
    let mut out = [Ready { token: 0, bits: 0 }; 16];
    let (n, more) = w.take(tid, 16, &mut out);
    assert!(!more);
    out[..n].to_vec()
}

fn harvest(w: &mut Watches, tid: u32) -> Option<(u64, Vec<Ready>, bool)> {
    let mut out = [Ready { token: 0, bits: 0 }; MAX_ENTRIES];
    w.harvest(tid, MAX_ENTRIES, &mut out).map(|(seq, n, more)| (seq, out[..n].to_vec(), more))
}
