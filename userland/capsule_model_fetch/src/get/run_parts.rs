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

//! Small answers `qwen get` asks along the way: how much of a tier is here,
//! the route as the store is told it, and a file's pin cut short.

use alloc::format;
use alloc::string::String;

use crate::catalogue::{File, Tier};
use crate::net::Route;
use crate::status_wire::{DIRECT, TOR};
use crate::tiers::{status, Status};

/* Bytes of `tier` the volume holds already, whole files and kept parts. */
pub(super) fn have(tier: &Tier) -> u64 {
    match status(tier) {
        Status::Installed => tier.bytes(),
        Status::Partial(have) => have,
        _ => 0,
    }
}

/* The route as the store is told it. */
pub(super) fn code(route: Route) -> u8 {
    match route {
        Route::Anon(_) => TOR,
        Route::Direct => DIRECT,
        Route::Nym(_) | Route::Down(_) => 0,
    }
}

/* The first eight bytes of a file's pinned SHA-256, in hex. */
pub(super) fn short(f: &File) -> String {
    f.sha256[..8].iter().map(|b| format!("{b:02x}")).collect()
}
