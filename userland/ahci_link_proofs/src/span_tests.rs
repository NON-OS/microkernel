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

//! What a command may name before it is built: sectors inside the served
//! disk and inside 48 bits, and one PRD entry whose byte count is even, at
//! most 4 MiB and never more than the data buffer the driver owns.

use crate::engine::prd_count::data_bytes;
use crate::engine::span::within;
use crate::identity::capacity;
use crate::identity_hostile::{rounds, seeded, xorshift};
use crate::identity_tests::{qemu_block, rw_body, LBA48_LIMIT};
use crate::rw_parse::parse;

/// The span rule restated in u128, where nothing wraps.
fn inside(capacity: u64, lba: u64, sectors: u32) -> bool {
    let end = u128::from(lba) + u128::from(sectors);
    sectors != 0 && end <= u128::from(capacity) && end <= u128::from(LBA48_LIMIT)
}

#[test]
fn a_span_must_name_a_sector_and_end_inside_the_disk() {
    let capacity = 1000;
    assert!(!within(capacity, 0, 0), "no sectors");
    assert!(!within(capacity, 999, 0), "no sectors at the last LBA");
    assert!(within(capacity, 0, 1), "the first sector");
    assert!(within(capacity, 999, 1), "the last sector");
    assert!(within(capacity, 936, 64), "a full buffer ending on the last sector");
    assert!(!within(capacity, 937, 64), "a full buffer one sector past the end");
    assert!(!within(capacity, 1000, 1), "the first LBA past the end");
    assert!(!within(0, 0, 1), "a disk with no sectors");
}

#[test]
fn a_span_that_wraps_u64_lies_nowhere() {
    assert!(!within(u64::MAX, u64::MAX, 1));
    assert!(!within(u64::MAX, u64::MAX - 1, 2));
    assert!(!within(u64::MAX, u64::MAX - 62, 64));
}

#[test]
fn a_span_past_48_bits_is_refused_whatever_capacity_says() {
    assert!(within(u64::MAX, LBA48_LIMIT - 1, 1), "the last LBA a FIS carries");
    assert!(!within(u64::MAX, LBA48_LIMIT, 1), "the first LBA a FIS would wrap to 0");
    assert!(!within(u64::MAX, LBA48_LIMIT - 1, 2));
    assert!(!within(u64::MAX, LBA48_LIMIT + 5, 1));
}

#[test]
fn hostile_spans_are_inside_exactly_when_the_rule_says() {
    for seed in 1..rounds(200_000) {
        let mut s = seeded(seed);
        let r = xorshift(&mut s);
        let capacity = match r % 4 {
            0 => xorshift(&mut s) % 2048,
            1 => LBA48_LIMIT - xorshift(&mut s) % 4,
            2 => u64::MAX - xorshift(&mut s) % 4,
            _ => xorshift(&mut s),
        };
        let lba = match (r >> 2) % 4 {
            0 => capacity.wrapping_sub(xorshift(&mut s) % 80),
            1 => u64::MAX - xorshift(&mut s) % 80,
            2 => LBA48_LIMIT - xorshift(&mut s) % 80,
            _ => xorshift(&mut s),
        };
        let sectors = match (r >> 4) % 3 {
            0 => (xorshift(&mut s) % 70) as u32,
            1 => u32::MAX - (xorshift(&mut s) % 4) as u32,
            _ => xorshift(&mut s) as u32,
        };
        assert_eq!(
            within(capacity, lba, sectors),
            inside(capacity, lba, sectors),
            "seed {seed}: capacity {capacity:#x} lba {lba:#x} sectors {sectors}"
        );
    }
}

#[test]
fn every_request_the_parser_passes_on_a_served_disk_is_built_inside_it() {
    /*
     * The parser answers the client; `within` and `data_bytes` gate the
     * command. On any capacity IDENTIFY lets through, the two never
     * disagree: what the client may ask, the engine builds, and no further.
     */
    for seed in 1..rounds(100_000) {
        let mut s = seeded(seed);
        let served = match capacity(&qemu_block(1 + xorshift(&mut s) % (LBA48_LIMIT - 1))) {
            Ok(n) => n,
            Err(e) => panic!("seed {seed}: a QEMU block was refused: {e:?}"),
        };
        let lba = if xorshift(&mut s) & 1 == 0 {
            served.saturating_sub(xorshift(&mut s) % 80)
        } else {
            xorshift(&mut s) % served
        };
        let n = (xorshift(&mut s) % 70) as u32;
        let parsed = parse(&rw_body(lba, n), served);
        let engine = within(served, lba, n) && data_bytes(n).is_some();
        assert_eq!(parsed.is_ok(), engine, "seed {seed}: lba {lba} n {n} on {served}");
    }
}
