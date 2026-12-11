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
//! The page read to the nanosecond (clock_page::ns_at): a counter value as
//! nanoseconds since the clock zero is the kernel date of an input post
//! at that counter value (input_ring/posted_at.rs), and floors to the
//! milliseconds the page reads. So the compositor date of a flip and the
//! kernel date of the post it shows are on one clock.

use std::sync::atomic::AtomicU64;

use super::clock_layout as k;
use super::clock_reader as r;
use super::posted_at::posted_ns;

fn page() -> Vec<AtomicU64> {
    (0..k::WORDS).map(|_| AtomicU64::new(0)).collect()
}

#[test]
fn a_counter_reads_as_the_kernels_date_of_a_post() {
    let p = page();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    for _ in 0..20_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let hz = 1 + seed % 6_000_000_000;
        let boot = seed.rotate_left(17) >> 8;
        let count = boot.wrapping_add(seed >> 20);
        k::publish(&p, &k::Values { flags: k::FLAG_USER_COUNTER, hz, boot_count: boot });
        let ns = r::ns_at(&p, count).expect("a written page");
        assert_eq!(ns, posted_ns(count.saturating_sub(boot), hz, 0), "{count} at {hz} Hz");
        assert_eq!(Some(ns / 1_000_000), r::read(&p, || count), "floors to the page's ms");
    }
}

#[test]
fn a_page_without_a_readable_counter_gives_no_nanoseconds() {
    let p = page();
    assert_eq!(r::ns_at(&p, 1234), None, "an unwritten page");
    k::publish(&p, &k::Values { flags: 0, hz: 1_000_000_000, boot_count: 0 });
    assert_eq!(r::ns_at(&p, 1234), None, "a counter user code may not read");
    k::publish(
        &p,
        &k::Values { flags: k::FLAG_USER_COUNTER, hz: 1_000_000_000, boot_count: 5_000 },
    );
    assert_eq!(r::ns_at(&p, 4_000), Some(0), "a counter before the zero reads as the zero");
}
