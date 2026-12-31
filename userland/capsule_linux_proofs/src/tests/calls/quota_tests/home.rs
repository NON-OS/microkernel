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

//! A home's own quota (declared::HOME, HOME_NAMES, or more for a listing
//! home_listings.rs names) and every home's together (declared::HOMES): past
//! any is ENOSPC, a shrink always passes, and the ceilings are ones the
//! store carries beside every family's scratch.

use crate::calls::loadavg::declared::{HOME, HOMES, HOME_MOST, HOME_NAMES, PRIVATE};
use crate::calls::loadavg::space::quota::{allows, home_allows_in, Kept};
use crate::linux::abi::errno::ENOSPC;

fn k(bytes: u64, names: u64) -> Kept {
    Kept { bytes, names }
}

/// A home of `home` bytes and the ordinary names, every home held to HOMES,
/// as home_size.rs chooses for any listing but that of a toolchain image.
fn home_allows(now: Kept, then: Kept, all: (u64, u64), home: u64) -> Result<(), i64> {
    home_allows_in(now, then, all, k(home, HOME_NAMES), HOMES)
}

#[test]
fn a_home_grows_to_its_ceiling_and_no_further() {
    assert_eq!(home_allows(k(0, 0), k(HOME, HOME_NAMES), (0, HOME), HOME), Ok(()));
    assert_eq!(home_allows(k(HOME, 1), k(HOME + 1, 1), (HOME, HOME + 1), HOME), Err(ENOSPC));
    assert_eq!(home_allows(k(0, HOME_NAMES), k(0, HOME_NAMES + 1), (0, 0), HOME), Err(ENOSPC));
}

#[test]
fn every_home_together_is_held_to_homes() {
    let all = (HOMES - 10, HOMES + 10);
    assert_eq!(home_allows(k(0, 1), k(20, 1), all, HOME), Err(ENOSPC), "one app under its own");
    assert_eq!(home_allows(k(0, 1), k(10, 1), (HOMES - 10, HOMES), HOME), Ok(()));
}

#[test]
fn a_full_home_still_shrinks_and_removes() {
    let over = k(HOME + 5, HOME_NAMES + 2);
    assert_eq!(
        home_allows(over, k(HOME + 1, HOME_NAMES + 1), (HOMES + 5, HOMES + 1), HOME),
        Ok(())
    );
}

#[test]
fn the_home_and_the_scratch_are_held_apart() {
    // A home at its ceiling leaves a scratch with room, and the other way.
    assert_eq!(allows(k(0, 0), k(PRIVATE, 1)), Ok(()));
    assert_eq!(home_allows(k(HOME, 1), k(HOME, 1), (HOME, HOME), HOME), Ok(()));
}

/// Monero's wallet saves its cache whole beside the last: two copies of
/// about 21 MB, which its listing's home holds and an ordinary one refuses.
#[test]
fn a_larger_home_holds_a_wallets_two_copies() {
    let (copies, all) = (k(42 << 20, 3), (0, 42 << 20));
    assert_eq!(home_allows(k(21 << 20, 2), copies, all, HOME), Err(ENOSPC), "16 MiB");
    assert_eq!(home_allows(k(21 << 20, 2), copies, all, HOME_MOST), Ok(()), "64 MiB");
    assert_eq!(home_allows(k(0, 1), k(HOME_MOST + 1, 1), all, HOME_MOST), Err(ENOSPC));
    const { assert!(HOME_MOST + 4 * HOME <= HOMES, "the wallet's home beside four others") };
}

/// Telegram's first start, before any sign-in, as counted on the host from
/// 5.0.1-r6: 37 names and 14375967 bytes at scale 1, 54426967 bytes at any
/// larger scale. Its listing's home holds either with room for the account
/// beside it; an ordinary one is all but full at scale 1 and refuses the
/// larger cache.
#[test]
fn a_larger_home_holds_telegrams_first_start() {
    let (small, large) = (k(14_375_967, 37), k(54_426_967, 37));
    assert_eq!(home_allows(k(0, 0), large, (0, large.bytes), HOME), Err(ENOSPC), "16 MiB");
    assert_eq!(home_allows(k(0, 0), large, (0, large.bytes), HOME_MOST), Ok(()), "64 MiB");
    assert_eq!(home_allows(k(0, 0), small, (0, small.bytes), HOME), Ok(()));
    // Past the scale-1 cache an ordinary home has under 2.5 MiB left.
    assert!(HOME - small.bytes < 5 << 19);
    // Beside the larger cache, its own home keeps more than 12 MiB.
    assert!(HOME_MOST - large.bytes > 12 << 20);
}

/// The same first start of the app image's 6.3.4-r0, counted on the host in
/// a chroot of the image: 31 names and 14848864 bytes at scale 1, 56284438
/// bytes at scale 2. Its home holds either, with more than 10 MiB beside
/// the larger cache; an ordinary home refuses it.
#[test]
fn a_larger_home_holds_the_telegram_images_first_start() {
    let (small, large) = (k(14_848_864, 31), k(56_284_438, 31));
    assert_eq!(home_allows(k(0, 0), large, (0, large.bytes), HOME), Err(ENOSPC), "16 MiB");
    assert_eq!(home_allows(k(0, 0), large, (0, large.bytes), HOME_MOST), Ok(()), "64 MiB");
    assert_eq!(home_allows(k(0, 0), small, (0, small.bytes), HOME), Ok(()));
    assert!(HOME_MOST - large.bytes > 10 << 20);
}
