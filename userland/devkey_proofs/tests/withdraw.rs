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
//! One ask waits per asker, and only the asker takes it back: the kernel
//! withdraws it once and the kept proposal is gone, with nothing sealed.

use devkey_proofs::flow::{ask, done, withdraw};
use devkey_proofs::pending::{Pending, SLOTS, STALE_MS};

const SUM: Option<(&str, &str, [u8; 32])> = Some(("app", "app-0102030405060708", [9; 32]));

fn asked(t: &mut Pending, pid: u32, ticket: u64, now: u64) -> Result<u64, i32> {
    ask(t, pid, b"kept", SUM, b"app", [4; 16], now, |_, _, _, _| Ok(ticket))
}

#[test]
fn a_second_ask_from_one_asker_is_busy_and_never_reaches_the_kernel() {
    let mut t = Pending::new();
    assert_eq!(asked(&mut t, 7, 1, 1_000), Ok(1));
    let mut kernel = 0;
    let r = ask(&mut t, 7, b"other", SUM, b"app", [4; 16], 2_000, |_, _, _, _| {
        kernel += 1;
        Ok(2)
    });
    assert_eq!((r, kernel), (Err(-16), 0));
    assert_eq!(asked(&mut t, 8, 3, 2_000), Ok(3), "another asker still has a slot");
    const { assert!(SLOTS > 2) };
    assert_eq!(asked(&mut t, 7, 4, 1_001 + STALE_MS), Ok(4), "its own stale ask is dropped");
    assert!(t.find(1).is_none());
}

#[test]
fn only_the_asker_withdraws_and_the_kernel_is_told_once() {
    let mut t = Pending::new();
    assert_eq!(asked(&mut t, 7, 5, 1_000), Ok(5));
    let mut told = Vec::new();
    assert_eq!(
        withdraw(&mut t, 8, 5, |k| {
            told.push(k);
            0
        }),
        Err(-13)
    );
    assert!(told.is_empty() && t.find(5).is_some(), "another pid changes nothing");
    assert_eq!(
        withdraw(&mut t, 7, 5, |k| {
            told.push(k);
            0
        }),
        Ok(())
    );
    assert_eq!(told, [5]);
    assert!(t.find(5).is_none());
    assert_eq!(
        withdraw(&mut t, 7, 5, |k| {
            told.push(k);
            0
        }),
        Err(-2),
        "gone"
    );
    assert_eq!(told, [5]);
    let mut sealed = false;
    let r = done(
        &mut t,
        7,
        5,
        |_, _, _| 0,
        |_| {
            sealed = true;
            Some(Vec::new())
        },
    );
    assert!(r.is_err() && !sealed, "nothing is sealed for a withdrawn ask");
    assert_eq!(asked(&mut t, 7, 6, 1_001), Ok(6), "the asker may ask again");
}

#[test]
fn a_withdraw_the_kernel_no_longer_holds_still_drops_the_ask() {
    let mut t = Pending::new();
    assert_eq!(asked(&mut t, 7, 5, 1_000), Ok(5));
    assert_eq!(withdraw(&mut t, 7, 5, |_| -2), Ok(()));
    assert!(t.find(5).is_none());
}
