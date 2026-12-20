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

//! A throughput run reads whole commands up from LBA 0 and never past the
//! end of the namespace or RUN_BYTES, and its rate is in decimal MB/s, as
//! drives are rated. A rate printed wrong would pass or fail O-D1 on a
//! number the drive never reached.

use crate::throughput_plan::{mb_per_s, Plan, RUN_BYTES};

#[test]
fn a_large_drive_reads_one_gib_in_its_largest_commands() {
    let p = Plan::new(1 << 31, 512, 64).expect("a plan");
    assert_eq!(p, Plan { sectors: 64, commands: RUN_BYTES / (64 * 512) });
    assert_eq!((p.lba(0), p.lba(1)), (0, 64));
    assert_eq!(p.command_bytes(512) * p.commands, RUN_BYTES);
    let q = Plan::new(1 << 28, 4096, 8).expect("a plan");
    assert_eq!(q.command_bytes(4096), 32 << 10);
}

#[test]
fn a_drive_smaller_than_the_run_is_read_to_its_last_whole_command() {
    let p = Plan::new(100, 512, 64).expect("a plan");
    assert_eq!(p.commands, 1);
    assert!(p.lba(p.commands - 1) + p.sectors as u64 <= 100);
}

#[test]
fn no_command_fits_and_no_plan_is_made() {
    assert_eq!(Plan::new(63, 512, 64), None);
    assert_eq!(Plan::new(1 << 30, 512, 0), None);
    assert_eq!(Plan::new(1 << 30, 0, 64), None);
    assert_eq!(Plan::new(0, 512, 64), None);
}

#[test]
fn every_plan_stays_inside_the_namespace_and_the_run() {
    for lba_size in [512u32, 4096] {
        for max in [1u32, 7, 8, 64, 256] {
            for capacity in [0u64, 1, 63, 64, 65, 1 << 20, (1 << 21) + 3, u64::MAX / 4096] {
                let Some(p) = Plan::new(capacity, lba_size, max) else {
                    assert!(capacity < max as u64, "{capacity} {lba_size} {max}");
                    continue;
                };
                let end = p.lba(p.commands - 1) + p.sectors as u64;
                assert!(end <= capacity, "{capacity} {lba_size} {max}");
                assert!(p.commands * p.command_bytes(lba_size) <= RUN_BYTES);
                let shortfall = RUN_BYTES.min(capacity * lba_size as u64) - end * lba_size as u64;
                assert!(shortfall < p.command_bytes(lba_size), "{capacity} {lba_size} {max}");
            }
        }
    }
}

#[test]
fn the_rate_is_decimal_megabytes_a_second() {
    assert_eq!(mb_per_s(1_000_000_000, 1000), Some(1000));
    assert_eq!(mb_per_s(RUN_BYTES, 1000), Some(1073));
    assert_eq!(mb_per_s(RUN_BYTES, 1), Some(1_073_741));
    assert_eq!(mb_per_s(999, 1), Some(0));
    assert_eq!(mb_per_s(RUN_BYTES, 0), None);
    assert_eq!(mb_per_s(u64::MAX, 1), Some(u64::MAX / 1000));
}
