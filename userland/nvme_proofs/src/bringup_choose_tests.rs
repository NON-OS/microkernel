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

//! Which of several controllers is served: the disk that carries NONOS first,
//! then a disk with I/O queues before an Optane cache module, and a failed
//! disk retried while the bring-up budget has room for it.

use crate::choice::{choose, settled, Choice, Outcome, Try};
use crate::marks::{marked, spot, PLAN_BYTE, PLAN_MAGIC, STORE_BYTE, STORE_MAGIC};

/// A try without NONOS on it.
fn blank(cache: bool, outcome: Outcome) -> Try {
    Try { cache, outcome, nonos: false }
}
use crate::rank::{is_cache_module, try_order};

#[test]
fn an_optane_cache_module_is_tried_after_every_disk() {
    assert!(is_cache_module(0x8086, 0x2522));
    assert!(!is_cache_module(0x8086, 0x2700), "an Optane SSD is a disk");
    assert!(!is_cache_module(0x144d, 0x2522), "the id is Intel's alone");
    let ids = [(0x8086, 0x2522), (0x144d, 0xa808), (0x8086, 0xf1a8)];
    let mut order = [0usize; 4];
    assert_eq!(try_order(&ids, &mut order), 3);
    assert_eq!(&order[..3], &[1, 2, 0]);
    // Only a cache module: it is still tried.
    assert_eq!(try_order(&[(0x8086, 0x2522)], &mut order), 1);
    assert_eq!(order[0], 0);
    // More controllers than room: the first that fit, disks first.
    let many = [(1, 1), (0x8086, 0x2522), (2, 2), (3, 3), (4, 4), (5, 5)];
    assert_eq!(try_order(&many, &mut order), 4);
    assert_eq!(order, [0, 2, 3, 4]);
}

#[test]
fn past_the_wait_a_disk_with_io_is_served_and_a_failed_disk_is_retried() {
    use Outcome::{Failed, Io, NoIo};
    // (cache, outcome) in the order tried -> choice, none carrying NONOS and
    // the wait over: as before the NONOS preference.
    let cases: &[(&[(bool, Outcome)], Choice)] = &[
        (&[(false, Io)], Choice::Serve(0)),
        (&[(false, NoIo), (false, Io)], Choice::Serve(1)),
        (&[(false, Io), (true, Io)], Choice::Serve(0)),
        (&[(false, NoIo), (true, Io)], Choice::Serve(1)),
        (&[(false, Failed), (true, Io)], Choice::Retry),
        (&[(false, Failed), (false, Io)], Choice::Serve(1)),
        (&[(false, NoIo)], Choice::Serve(0)),
        (&[(false, NoIo), (true, NoIo)], Choice::Serve(0)),
        (&[(true, NoIo)], Choice::Serve(0)),
        (&[(true, Io)], Choice::Serve(0)),
        (&[(false, Failed)], Choice::Retry),
        (&[(true, Failed)], Choice::Retry),
        (&[], Choice::Retry),
    ];
    for (tries, want) in cases {
        let tries: Vec<Try> = tries.iter().map(|&(c, o)| blank(c, o)).collect();
        assert_eq!(choose(&tries, false), *want, "{tries:?}");
    }
    // Whatever the tries, a choice serves one that came up.
    let all = [Failed, NoIo, Io];
    for a in 0..12 {
        for b in 0..12 {
            for wait in [false, true] {
                let t =
                    |n: usize| Try { cache: n % 2 == 1, outcome: all[n / 2 % 3], nonos: n >= 6 };
                let tries = [t(a), t(b)];
                if let Choice::Serve(i) = choose(&tries, wait) {
                    assert_ne!(tries[i].outcome, Failed);
                }
            }
        }
    }
}

#[test]
fn the_disk_that_carries_nonos_is_served_over_a_blank_one() {
    use Outcome::{Failed, Io};
    let nonos = Try { cache: false, outcome: Io, nonos: true };
    for wait in [false, true] {
        assert_eq!(choose(&[blank(false, Io), nonos], wait), Choice::Serve(1));
        assert_eq!(choose(&[nonos, blank(false, Io)], wait), Choice::Serve(0));
        assert_eq!(choose(&[blank(false, Failed), nonos], wait), Choice::Serve(1));
    }
    // A cache module that carries NONOS before a blank disk.
    let cached = Try { cache: true, ..nonos };
    assert_eq!(choose(&[blank(false, Io), cached], false), Choice::Serve(1));
    assert!(settled(nonos));
    assert!(!settled(blank(false, Io)), "a blank disk does not end the walk");
    assert!(!settled(cached) && !settled(Try { outcome: Failed, ..nonos }));
}

#[test]
fn a_failed_disk_holds_back_a_blank_one_only_while_the_wait_lasts() {
    use Outcome::{Failed, Io};
    let tries = [blank(false, Failed), blank(false, Io)];
    assert_eq!(choose(&tries, true), Choice::Retry, "it may be the NONOS disk, late");
    assert_eq!(choose(&tries, false), Choice::Serve(1), "past the wait, the blank disk");
    assert_eq!(choose(&[blank(true, Failed), blank(false, Io)], true), Choice::Serve(1));
}

#[test]
fn the_marks_are_found_at_their_bytes_on_either_block_size() {
    assert_eq!(spot(STORE_BYTE, 512, 1 << 20), Some((256, 0)));
    assert_eq!(spot(STORE_BYTE, 4096, 1 << 20), Some((32, 0)));
    assert_eq!(spot(PLAN_BYTE, 512, 1 << 20), Some((245_760, 0)));
    assert_eq!(spot(PLAN_BYTE, 4096, 1 << 20), Some((30_720, 0)));
    assert_eq!(spot(PLAN_BYTE, 512, 245_760), None, "past the end of a small disk");
    assert_eq!(spot(STORE_BYTE + 100, 4096, 1 << 20), Some((32, 100)));
    assert_eq!(spot(STORE_BYTE, 0, 1 << 20), None);
    let mut block = vec![0u8; 4096];
    block[100..108].copy_from_slice(STORE_MAGIC);
    assert!(marked(&block, 100, STORE_MAGIC));
    assert!(!marked(&block, 0, STORE_MAGIC) && !marked(&block, 100, PLAN_MAGIC));
    assert!(!marked(&block, 4092, STORE_MAGIC), "a magic cut off by the block end");
}
