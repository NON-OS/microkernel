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

//! How fast the boot read went: each payload request is counted with the
//! bytes it asked of the disk, the time is that spent reading, and the line
//! says a rate only when there was time to measure.

use super::blk::load::rate::ReadRate;
use super::blk::load::{Load, Step};
use super::fixture::{bytes, image, install, refs, Layout};

#[test]
fn a_load_counts_every_payload_byte_it_asked_for() {
    // Two payloads over one request each, and one over three: 32 KiB a request.
    let files = vec![
        (String::from("/a"), bytes(1, 1000)),
        (String::from("/b"), bytes(2, 512)),
        (String::from("/c"), bytes(3, 70 * 1024)),
    ];
    install(&image(&refs(&files), Layout::Packer));
    let mut load = Load::begin().expect("a store");
    let rate = loop {
        let before = load.rate();
        match load.step_for(8) {
            Step::More => assert!(load.rate().busy_ms >= before.busy_ms, "time only adds up"),
            Step::Done(_, refused) => {
                assert_eq!(refused, 0);
                break load.rate();
            }
            Step::Failed(e) => panic!("{e:?}"),
        }
    };
    assert_eq!(rate.requests, 5, "1 + 1 + 3 requests: {rate:?}");
    assert_eq!(rate.timed, 5, "every request timed: {rate:?}");
    assert_eq!(rate.in_call_ns, 5 * 20_000, "20 us each on the host counter: {rate:?}");
    assert_eq!(rate.bytes, 1024 + 512 + 70 * 1024, "whole sectors: {rate:?}");
}

#[test]
fn the_rate_is_over_the_time_spent_reading() {
    let r = ReadRate { bytes: 10 << 20, requests: 320, busy_ms: 500, ..Default::default() };
    assert_eq!(r.kib_per_s(), Some(20 * 1024));
    let line = r.line();
    assert_eq!(
        line,
        "[VFSD] store read at boot: 10240 KiB in 320 requests, 500 ms reading, 20480 KiB/s\n"
    );
    let quick = ReadRate { bytes: 4096, requests: 1, busy_ms: 0, ..Default::default() };
    assert_eq!(quick.kib_per_s(), None);
    assert!(quick.line().ends_with("too quick to time\n"), "{}", quick.line());
    let mut counted = ReadRate::default();
    counted.read(512);
    counted.read(32 * 1024);
    assert_eq!((counted.bytes, counted.requests), (512 + 32 * 1024, 2));
    let full = ReadRate { bytes: u64::MAX, requests: 1, busy_ms: 1, ..Default::default() };
    assert!(full.kib_per_s().is_some(), "no overflow");
}

#[test]
fn a_timed_read_says_its_time_in_the_call_and_in_vfs_apart() {
    let mut r = ReadRate { bytes: 10 << 20, requests: 320, busy_ms: 500, ..Default::default() };
    for i in 0..320u64 {
        r.timed(if i == 7 { 900_000 } else { 1_000_000 + i });
    }
    assert_eq!(r.slow, 320, "every request over 0.5 ms");
    let mut quick = ReadRate { bytes: 1 << 20, requests: 2, busy_ms: 1, ..Default::default() };
    quick.timed(100_000);
    quick.timed(600_000);
    assert_eq!((quick.slow, quick.longest_ns), (1, 600_000));
    assert_eq!(quick.split_us(), Some((350, 600, 150)), "1 ms busy, 700 us in the call");
    assert_eq!(
        quick.line(),
        "[VFSD] store read at boot: 1024 KiB in 2 requests, 1 ms reading, 1024000 KiB/s; a \
         request 350 us in the kernel and driver (longest 600 us, 1 over 0.5 ms), 150 us in vfs\n"
    );
    assert_eq!(ReadRate::default().split_us(), None, "no request timed, no split");
}
