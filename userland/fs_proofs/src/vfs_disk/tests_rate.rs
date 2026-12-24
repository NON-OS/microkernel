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
    assert_eq!(rate.bytes, 1024 + 512 + 70 * 1024, "whole sectors: {rate:?}");
}

#[test]
fn the_rate_is_over_the_time_spent_reading() {
    let r = ReadRate { bytes: 10 << 20, requests: 320, busy_ms: 500 };
    assert_eq!(r.kib_per_s(), Some(20 * 1024));
    let line = r.line();
    assert_eq!(
        line,
        "[VFSD] store read at boot: 10240 KiB in 320 requests, 500 ms reading, 20480 KiB/s\n"
    );
    let quick = ReadRate { bytes: 4096, requests: 1, busy_ms: 0 };
    assert_eq!(quick.kib_per_s(), None);
    assert!(quick.line().ends_with("too quick to time\n"), "{}", quick.line());
    let mut counted = ReadRate::default();
    counted.read(512);
    counted.read(32 * 1024);
    assert_eq!((counted.bytes, counted.requests), (512 + 32 * 1024, 2));
    let full = ReadRate { bytes: u64::MAX, requests: 1, busy_ms: 1 };
    assert!(full.kib_per_s().is_some(), "no overflow");
}
