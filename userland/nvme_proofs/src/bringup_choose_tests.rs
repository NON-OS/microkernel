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

//! Which of several controllers is served: a disk with I/O queues before an
//! Optane cache module, and a failed disk retried.

use crate::choice::{choose, settled, Choice, Outcome};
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
fn the_served_controller_is_a_disk_with_io_and_a_failed_disk_is_retried() {
    use Outcome::{Failed, Io, NoIo};
    // (cache, outcome) in the order tried -> choice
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
        assert_eq!(choose(tries), *want, "{tries:?}");
    }
    assert!(settled(false, Io));
    assert!(!settled(true, Io) && !settled(false, NoIo) && !settled(false, Failed));
    // Whatever the tries, a choice serves one that came up.
    let all = [Failed, NoIo, Io];
    for a in 0..6 {
        for b in 0..6 {
            for c in 0..6 {
                let tries = [(a >= 3, all[a % 3]), (b >= 3, all[b % 3]), (c >= 3, all[c % 3])];
                if let Choice::Serve(i) = choose(&tries) {
                    assert_ne!(tries[i].1, Failed);
                }
            }
        }
    }
}
