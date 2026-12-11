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

//! The probe arithmetic against values worked out by hand, and its lines
//! against the pattern tools/nonos_records/parse.py reads.

use crate::stats::*;

#[test]
fn percentile_is_nearest_rank() {
    let sorted: Vec<u64> = (1..=100).collect();
    assert_eq!(percentile(&sorted, 50), Some(50));
    assert_eq!(percentile(&sorted, 99), Some(99));
    assert_eq!(percentile(&sorted, 100), Some(100));
    assert_eq!(percentile(&sorted, 1), Some(1));
    // Ten samples: p99 is the largest, never a value between two samples.
    let ten = [10, 20, 30, 40, 50, 60, 70, 80, 90, 1000];
    assert_eq!(percentile(&ten, 50), Some(50));
    assert_eq!(percentile(&ten, 99), Some(1000));
    assert_eq!(percentile(&[7], 50), Some(7));
}

#[test]
fn percentile_refuses_what_has_none() {
    assert_eq!(percentile(&[], 50), None);
    assert_eq!(percentile(&[1, 2], 0), None);
    assert_eq!(percentile(&[1, 2], 101), None);
}

#[test]
fn spread_sorts_and_scales() {
    // A 2 GHz counter: 2 000 ticks is one microsecond.
    let mut ticks = [6_000, 2_000, 4_000, 200_000];
    let s = spread(&mut ticks, 2_000_000_000, US).unwrap();
    assert_eq!(ticks, [2_000, 4_000, 6_000, 200_000]);
    assert_eq!(s, Spread { n: 4, p50: 2.0, p99: 100.0, max: 100.0 });
    assert_eq!(spread(&mut [], 2_000_000_000, US), None);
}

#[test]
fn rate_in_mib_a_second() {
    // 64 MiB in half a second of a 3 GHz counter.
    assert_eq!(mib_per_s(64 * MIB, 1_500_000_000, 3_000_000_000), Some(128.0));
    assert_eq!(mib_per_s(MIB, 0, 3_000_000_000), None);
    assert_eq!(mib_per_s(MIB, 10, 0), None);
    assert_eq!(scale(5, 0, US), 0.0);
}

#[test]
fn random_blocks_stay_whole_and_inside() {
    let (file, block) = (256 * MIB, 4096);
    let mut r = 0;
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..2_000 {
        r = next_random(r);
        assert_ne!(r, 0);
        let at = block_at(r, file, block);
        assert_eq!(at % block, 0);
        assert!(at + block <= file);
        seen.insert(at);
    }
    // 65 536 blocks: 2 000 draws land on nearly as many different ones.
    assert!(seen.len() > 1_950, "{}", seen.len());
    assert_eq!(block_at(r, 100, block), 0);
    assert_eq!(block_at(r, file, 0), 0);
}

#[test]
fn lines_read_as_the_host_tool_reads_them() {
    assert_eq!(
        rate_line("loopback_tcp_throughput", 2048.04, 64 * MIB),
        "[RECORD] loopback_tcp_throughput 2048.0 MiB/s n=67108864"
    );
    let s = Spread { n: 10_000, p50: 21.5, p99: 40.0, max: 512.25 };
    assert_eq!(
        spread_line("loopback_tcp_rtt", "us", &s),
        "[RECORD] loopback_tcp_rtt 21.500 us n=10000 p50=21.500 p99=40.000 max=512.250"
    );
    assert_eq!(
        skipped_line("linux_start_true", "no right"),
        "[RECORD] linux_start_true skipped no right"
    );
    assert_eq!(DONE, "[RECORD] done");
    // Every line fits one MkDebug call, 256 bytes, with its newline.
    assert!(spread_line(&"n".repeat(40), "us", &Spread { max: 1e12, ..s }).len() < 255);
}
