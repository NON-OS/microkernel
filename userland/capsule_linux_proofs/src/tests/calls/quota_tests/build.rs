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

//! The home of a toolchain image (declared::build_home, build_names,
//! homes_for): sized from the budget and names of the store, so a build that
//! fits on a machine is taken and one past it is ENOSPC, and every home
//! together leaves a quarter of the store with the rest. The sizes measured
//! on a Linux host with the toolchains of the images: cargo building
//! ripgrep 15.2.0 with no incremental state, 106 MB in 469 names; go
//! building a program that serves HTTP, 92 MB of cache in 1702 names and as
//! much again of work beside it (env.rs GOTMPDIR).

use super::ceiling::kept;
use crate::calls::loadavg::declared::{
    build_home, build_names, homes_for, HOMES, HOME_MOST, HOME_NAMES, PRIVATE_NAMES, STORE_FLOOR,
    STORE_NAMES_FLOOR,
};
use crate::calls::loadavg::space::quota::home_allows_in;
use crate::linux::abi::errno::ENOSPC;

/// capsule_vfs budget_size.rs for_ram and names_for: a quarter of memory
/// within 160 MiB and 4 GiB, a name for each 32 KiB within 8192 and 32768.
fn store(mib: u64) -> (u64, u64) {
    let budget = (mib << 20) / 4;
    let budget = budget.clamp(STORE_FLOOR, 4 << 30);
    (budget, (budget / (32 << 10)).clamp(STORE_NAMES_FLOOR, 32768))
}

/// A build home on a machine of `mib` MiB: its bytes, names and what all
/// homes keep.
fn home(mib: u64) -> (u64, u64, u64) {
    let (budget, names) = store(mib);
    (build_home(budget), build_names(names), homes_for(budget))
}

#[test]
fn the_smallest_store_gives_a_build_home_its_floor() {
    assert_eq!(home(512), (80 << 20, 512, HOMES), "160 MiB of store, 8192 names");
    assert!(build_home(0) == 80 << 20 && build_names(0) == 512, "a store that says nothing");
    const { assert!(80 << 20 > HOME_MOST && 512 > HOME_NAMES) };
}

#[test]
fn a_build_home_grows_with_the_machine() {
    // The 4g class of the test image: 3153 MiB the kernel gives its memory.
    let (bytes, names, every) = home(3153);
    assert_eq!(bytes, (3153u64 << 20) / 8, "half of a quarter of memory");
    assert_eq!(names, 25224 / 4 - PRIVATE_NAMES, "the quarter of an owner less the scratch");
    assert_eq!(every, (3153u64 << 20) / 4 / 4 * 3);
    assert_eq!(home(16 << 10), (2 << 30, 8192 - PRIVATE_NAMES, 3 << 30), "at the ceilings");
}

#[test]
fn a_build_measured_on_the_host_fits_the_4g_class_and_not_the_floor() {
    let ripgrep = kept(106 << 20, 469);
    let go_http = kept(2 * (92 << 20), 1702 + 787);
    for (build, at_floor) in [(ripgrep, false), (go_http, false)] {
        let (bytes, names, every) = home(3153);
        let home = kept(bytes, names);
        assert_eq!(home_allows_in(kept(0, 0), build, (0, build.bytes), home, every), Ok(()));
        let (bytes, names, every) = home_at_floor();
        let small = home_allows_in(kept(0, 0), build, (0, build.bytes), kept(bytes, names), every);
        assert_eq!(small.is_ok(), at_floor, "{build:?} at the floor");
    }
}

fn home_at_floor() -> (u64, u64, u64) {
    home(512)
}

#[test]
fn a_build_home_past_its_bytes_or_names_or_all_homes_is_enospc() {
    let (bytes, names, every) = home(3153);
    let home = kept(bytes, names);
    let full = kept(bytes, names);
    assert_eq!(home_allows_in(full, full.plus(kept(1, 0)), (0, 0), home, every), Err(ENOSPC));
    assert_eq!(home_allows_in(full, full.plus(kept(0, 1)), (0, 0), home, every), Err(ENOSPC));
    let all = (every, every + 1);
    assert_eq!(home_allows_in(kept(0, 0), kept(1, 1), all, home, every), Err(ENOSPC), "all homes");
    assert_eq!(home_allows_in(full, kept(bytes - 1, names), (every, every), home, every), Ok(()));
}

#[test]
fn every_home_together_leaves_a_quarter_of_the_store() {
    for mib in [512, 1024, 2048, 3153, 8192, 16384] {
        let (budget, _) = store(mib);
        let (bytes, _, every) = home(mib);
        assert!(every >= HOMES && bytes <= every, "{mib} MiB");
        assert!(budget <= STORE_FLOOR || every <= budget / 4 * 3, "{mib} MiB");
        assert!(bytes <= budget / 2, "{mib} MiB: one build home is half the store at most");
    }
}

/// home_size.rs calls the store, so its choice is pinned by its source: a
/// key or program of a toolchain image gives the build home, read from the
/// usage reply of the store, the smallest store when it does not answer, and
/// every run holds all homes to the share of the store.
#[test]
fn a_toolchain_image_is_given_its_build_home_as_it_opens() {
    let sizes =
        include_str!("../../../../../capsule_linux/src/linux/file/system/space/home_size.rs");
    let of = &sizes[sizes.find("pub fn of(").expect("of")..];
    let build = of.find("BUILD_HOMES.iter().any(|(key, prog)| key == listing || prog == program)");
    assert!(build.expect("by key or program") < of.find("LARGER_HOMES").expect("then listed"));
    assert!(of.contains("Sizes { bytes: build_home(budget), names: build_names(names), every }"));
    assert!(of.contains("let every = homes_for(budget);"), "every run, the share of the store");
    assert!(sizes.contains("Ok(((_, _, names), Some((budget, _)))) => (budget, u64::from(names)),"));
    assert!(sizes.contains("_ => (STORE_FLOOR, STORE_NAMES_FLOOR),"), "a store that says nothing");
}
