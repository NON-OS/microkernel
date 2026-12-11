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
//! The appearance epoch on the clock page: the kernel moves it on by one and
//! nothing else, publishing the clock leaves it, libc reads it whole or not
//! at all, and a page from before it still gives the clock but no epoch.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

use super::clock_layout as k;
use super::clock_reader as r;

fn page() -> Vec<AtomicU64> {
    (0..k::WORDS).map(|_| AtomicU64::new(0)).collect()
}

fn values() -> k::Values {
    k::Values { flags: k::FLAG_USER_COUNTER, hz: 1_000, boot_count: 0 }
}

#[test]
fn a_bump_moves_the_epoch_on_by_one_and_the_clock_leaves_it() {
    let p = page();
    k::publish(&p, &values());
    assert_eq!(r::appearance(&p), Some(0));
    for want in 1..=5 {
        k::bump_appearance(&p);
        assert_eq!(r::appearance(&p), Some(want));
    }
    k::publish(&p, &values());
    assert_eq!(r::appearance(&p), Some(5), "publishing the clock keeps the epoch");
    assert_eq!(r::read(&p, || 7_000), Some(7_000), "and the clock still reads");
}

#[test]
fn a_wrapped_epoch_still_reads_as_a_change() {
    let p = page();
    k::publish(&p, &values());
    p[k::W_APPEARANCE].store(u64::MAX, Ordering::Relaxed);
    let before = r::appearance(&p);
    k::bump_appearance(&p);
    assert_eq!(r::appearance(&p), Some(0));
    assert_ne!(r::appearance(&p), before);
}

#[test]
fn a_version_one_page_gives_the_clock_and_no_epoch() {
    let p = page();
    k::publish(&p, &values());
    p[k::W_VERSION].store(1, Ordering::Relaxed);
    assert_eq!(r::read(&p, || 5_000), Some(5_000));
    assert_eq!(r::appearance(&p), None);
    p[k::W_MAGIC].store(0xdead, Ordering::Relaxed);
    assert_eq!(r::appearance(&(page())), None, "an unwritten page");
}

#[test]
fn epoch_reads_during_writes_are_whole() {
    let p: Arc<Vec<AtomicU64>> = Arc::new(page());
    k::publish(&p, &values());
    let stop = Arc::new(AtomicBool::new(false));
    let writer = {
        let (p, stop) = (p.clone(), stop.clone());
        thread::spawn(move || {
            let mut n = 0u64;
            while !stop.load(Ordering::Relaxed) && n < 200_000 {
                k::bump_appearance(&p);
                n += 1;
            }
        })
    };
    let mut last = 0u64;
    for _ in 0..200_000 {
        if let Some(e) = r::appearance(&p) {
            assert!(e >= last, "the epoch went back: {e} after {last}");
            last = e;
        }
    }
    stop.store(true, Ordering::Relaxed);
    writer.join().expect("writer");
}

#[test]
fn the_counter_rate_is_given_only_where_user_code_may_read_the_counter() {
    let p = page();
    assert_eq!(r::counter_hz(&p), None, "an empty page gives no rate");
    k::publish(&p, &k::Values { flags: k::FLAG_USER_COUNTER, hz: 2_400_000_000, boot_count: 7 });
    assert_eq!(r::counter_hz(&p), Some(2_400_000_000));
    k::publish(&p, &k::Values { flags: 0, hz: 2_400_000_000, boot_count: 7 });
    assert_eq!(r::counter_hz(&p), None, "a counter user code may not read has no rate to give");
}
