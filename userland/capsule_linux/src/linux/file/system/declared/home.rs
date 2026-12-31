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

//! Home quotas: 16 MiB and 128 names per home, at most 64 MiB for a listed app; a build home
//! for a toolchain image, sized from the own budget of the store; and every home together held to a
//! share of that budget, never less than 128 MiB, asserted inside the 160 MiB floor of the store.

use super::sizes::PRIVATE_NAMES;

/*
 * The most the home of a family (file/private/home.rs) may keep, in bytes and in
 * names, and the most every home in the store keeps together, as the maintainers
 * ruled. A home lives in the memory of the store for the boot, beside the
 * family scratch, which keeps its own PRIVATE and PRIVATE_NAMES: a full
 * home is ENOSPC there and leaves /tmp writable, and a full /tmp leaves the
 * home. A listing named in app/home_listings.rs keeps more, at most
 * HOME_MOST: The wallet of Monero writes its cache whole beside the last, two
 * copies past 16 MiB each. Every home together stays inside the 160 MiB
 * the store gives its clients on the smallest machine, so no number of
 * apps' homes ends the store for the rest.
 */
pub const HOME: u64 = 16 << 20;
pub const HOME_MOST: u64 = 64 << 20;
pub const HOME_NAMES: u64 = 128;
pub const HOMES: u64 = 128 << 20;
// The store gives its clients' bytes no less than 160 MiB (capsule_vfs
// DATA_BYTES_MAX): the build itself holds the ceilings inside it.
const _: () = assert!(HOMES < STORE_FLOOR && HOME_MOST < HOMES && HOME < HOME_MOST);
const _: () = assert!(HOME_NAMES <= 128);

/*
 * A toolchain image (app/home_listings.rs BUILDS) compiles in its home: a
 * cargo build of ripgrep leaves some 106 MB in 469 names with no
 * incremental state, a Go program that serves HTTP 92 MB of cache in 1702
 * names beside as much again of work while it builds. No fixed size fits
 * every machine, so its home is sized from what the store itself holds
 * (capsule_vfs budget_size.rs, read through its usage reply): half its
 * bytes, and the names one owner may make there, a quarter of those of the store,
 * less the PRIVATE_NAMES of the scratch. A small machine gives less, and a
 * build past it is ENOSPC, said as a full home. Every home together is
 * held to three quarters of the bytes of the store, never less than HOMES, so a
 * quarter always stays with everything else that runs.
 */
/// The least the store gives its clients' bytes (capsule_vfs DATA_BYTES_MAX).
pub const STORE_FLOOR: u64 = 160 << 20;
/// The names the store holds on the smallest machine (capsule_vfs MAX_FILES).
pub const STORE_NAMES_FLOOR: u64 = 8192;
/// The largest file the store keeps (capsule_vfs MAX_FILE_BYTES): the most
/// a family holds of one file while it writes it.
pub const FILE_MOST: u64 = 256 << 20;

/// The bytes of a build home on a store of `budget` bytes.
pub const fn build_home(budget: u64) -> u64 {
    at_least(budget, STORE_FLOOR) / 2
}

/// The names of a build home on a store of `names` names.
pub const fn build_names(names: u64) -> u64 {
    (at_least(names, STORE_NAMES_FLOOR) / 4).saturating_sub(PRIVATE_NAMES)
}

/// What every home together may keep on a store of `budget` bytes.
pub const fn homes_for(budget: u64) -> u64 {
    at_least(at_least(budget, STORE_FLOOR) / 4 * 3, HOMES)
}

const fn at_least(n: u64, least: u64) -> u64 {
    if n < least {
        least
    } else {
        n
    }
}

// On the smallest store a build home is larger than any listed home, has
// more names than an ordinary one, and fits beside a listed one and the
// rest inside what all homes keep; no file is larger than the store keeps.
const _: () = assert!(build_home(STORE_FLOOR) > HOME_MOST);
const _: () = assert!(build_names(STORE_NAMES_FLOOR) > HOME_NAMES);
const _: () = assert!(build_home(STORE_FLOOR) <= homes_for(STORE_FLOOR));
const _: () = assert!(homes_for(STORE_FLOOR) < STORE_FLOOR);
const _: () = assert!(HOME_MOST < FILE_MOST);
