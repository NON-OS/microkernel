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

//! The kernel's SeqLock under concurrent use (NKA-2026-038). Two words are
//! always written equal, so a reader that ever sees them differ saw a torn
//! value. Run natively for many rounds, and under Miri, which reports any
//! data race the memory model forbids:
//!
//!     cargo +nightly-2026-01-16 miri test --lib seqlock::race_tests
//!
//! The lock had a plain data store a writer could start before its odd
//! sequence was visible and a plain copy in the reader, both racing, and a
//! safe `write` two threads could call at once. Miri reported a data race for
//! the reader and for two writers.

use std::sync::Arc;
use std::thread;

use super::SeqLock;

fn rounds() -> u64 {
    if cfg!(miri) {
        40
    } else {
        200_000
    }
}

#[test]
fn a_reader_never_sees_a_torn_value_while_one_thread_writes() {
    let lock = Arc::new(SeqLock::new([0u64, 0]));
    let writer = {
        let lock = Arc::clone(&lock);
        thread::spawn(move || {
            for k in 1..=rounds() {
                lock.write([k, k]);
            }
        })
    };
    for _ in 0..rounds() {
        let [a, b] = lock.read();
        assert_eq!(a, b, "torn read");
    }
    writer.join().unwrap();
    assert_eq!(lock.read(), [rounds(), rounds()]);
}

#[test]
fn two_writers_and_a_reader_never_tear_and_both_writers_land() {
    let lock = Arc::new(SeqLock::new([0u64, 0]));
    let writers: Vec<_> = [0u64, 1 << 32]
        .into_iter()
        .map(|tag| {
            let lock = Arc::clone(&lock);
            thread::spawn(move || {
                for k in 1..=rounds() {
                    lock.write([tag | k, tag | k]);
                }
            })
        })
        .collect();
    for _ in 0..rounds() {
        let [a, b] = lock.read();
        assert_eq!(a, b, "torn read");
    }
    for w in writers {
        w.join().unwrap();
    }
    let [a, b] = lock.read();
    assert_eq!(a, b);
    assert_eq!(a & 0xffff_ffff, rounds(), "the last write is some writer's last");
}
