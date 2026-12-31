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

//! The home size of this run: HOME, the larger size of a listed app, or the build home of a
//! toolchain image sized from the budget of the store, chosen once as its home opens; a const check
//! keeps each listed size above HOME and at most HOME_MOST.

/*
 * How much the home of this run keeps, in bytes and in names, and what
 * every home together may keep: declared::HOME and HOME_NAMES, or what the
 * listing the run started for is given (app/home_listings.rs), chosen once,
 * as its home opens. One capsule is one run, so one home. The home of a
 * toolchain image, and what all homes keep, follow the own budget and
 * names of the store, read once from its usage reply; a store that does not answer is
 * taken as the smallest, so the sizes never pass what any machine holds.
 */

use core::sync::atomic::{AtomicU64, Ordering};

use nonos_app_skeleton::clients::vfs;
use nonos_libc::mk_getpid;

use super::super::declared::{
    build_home, build_names, homes_for, HOME, HOMES, HOME_MOST, HOME_NAMES, STORE_FLOOR,
    STORE_NAMES_FLOOR,
};
use crate::linux::app::{BUILD_HOMES, LARGER_HOMES};

static BYTES: AtomicU64 = AtomicU64::new(HOME);
static NAMES: AtomicU64 = AtomicU64::new(HOME_NAMES);
static EVERY: AtomicU64 = AtomicU64::new(HOMES);

// No listing is given more than the store was sized for (declared::HOMES).
const _: () = {
    let mut i = 0;
    while i < LARGER_HOMES.len() {
        assert!(LARGER_HOMES[i].2 > HOME && LARGER_HOMES[i].2 <= HOME_MOST);
        i += 1;
    }
};

/// What a home keeps: bytes, names, and what every home together keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub bytes: u64,
    pub names: u64,
    pub every: u64,
}

/// The sizes of the home of the listing whose key is `listing`, or whose
/// policy names `program`, on a store of `budget` bytes and `names` names.
pub fn of(listing: &[u8; 32], program: &[u8; 32], budget: u64, names: u64) -> Sizes {
    let every = homes_for(budget);
    if BUILD_HOMES.iter().any(|(key, prog)| key == listing || prog == program) {
        return Sizes { bytes: build_home(budget), names: build_names(names), every };
    }
    let named = |(key, prog, _): &&([u8; 32], [u8; 32], u64)| key == listing || prog == program;
    let bytes = LARGER_HOMES.iter().find(named).map_or(HOME, |&(_, _, bytes)| bytes);
    Sizes { bytes, names: HOME_NAMES, every }
}

/// The budget and names of the store, as its usage reply gives them; those
/// of the smallest store when it gives none.
fn store() -> (u64, u64) {
    match vfs::usage_space(mk_getpid()) {
        Ok(((_, _, names), Some((budget, _)))) => (budget, u64::from(names)),
        _ => (STORE_FLOOR, STORE_NAMES_FLOOR),
    }
}

/// Chosen as the home opens, for the listing the policy names of the run.
pub fn choose(listing: &[u8; 32], program: &[u8; 32]) {
    let (budget, names) = store();
    let sizes = of(listing, program, budget, names);
    BYTES.store(sizes.bytes, Ordering::Relaxed);
    NAMES.store(sizes.names, Ordering::Relaxed);
    EVERY.store(sizes.every, Ordering::Relaxed);
}

/// The home size of this run, in bytes.
pub fn home_bytes() -> u64 {
    BYTES.load(Ordering::Relaxed)
}

/// The names the home of this run may hold.
pub fn home_names() -> u64 {
    NAMES.load(Ordering::Relaxed)
}

/// What every home together may keep, as this run counts them.
pub fn homes() -> u64 {
    EVERY.load(Ordering::Relaxed)
}
