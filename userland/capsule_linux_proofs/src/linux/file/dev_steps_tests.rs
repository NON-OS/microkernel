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

//! The random devices' reads (NKA-2026-118), against a kernel generator that
//! refuses any call past 4096 bytes as CryptoRandom does: a read of any size
//! up to 32 MiB arrives whole, a generator that gives nothing is an error,
//! never end of file, and a fault part way keeps what was copied.

use super::dev_steps::{read_steps, Stop, KERNEL_RANDOM_MAX};

const DEV_IO: &str = include_str!("../../../../capsule_linux/src/linux/file/dev_io.rs");
const MAX_SPAN: u64 = 1 << 20;

fn kernel(n: usize) -> Option<Vec<u8>> {
    (n as u64 <= KERNEL_RANDOM_MAX).then(|| (0..n).map(|i| i as u8).collect())
}

#[test]
fn a_read_of_any_size_arrives_whole() {
    let step = KERNEL_RANDOM_MAX.min(MAX_SPAN);
    for want in [1u64, 4095, 4096, 4097, 8192, 65_537, MAX_SPAN, 32 << 20] {
        let mut got = 0u64;
        let (done, stop) = read_steps(want, step, kernel, |at, b| {
            assert_eq!(at, got);
            got += b.len() as u64;
            true
        });
        assert_eq!((done, stop, got), (want, None, want), "{want}");
    }
}

#[test]
fn the_old_step_ended_every_large_read_at_zero() {
    assert_eq!(read_steps(8192, MAX_SPAN, kernel, |_, _| true), (0, Some(Stop::Generator)));
}

#[test]
fn a_failed_generator_or_fault_stops_where_it_is() {
    assert_eq!(read_steps(8192, 4096, |_| None, |_, _| true), (0, Some(Stop::Generator)));
    let mut steps = 0;
    let put = |_: u64, _: &[u8]| {
        steps += 1;
        steps < 3
    };
    assert_eq!(read_steps(8192 * 2, 4096, kernel, put), (8192, Some(Stop::Fault)));
}

#[test]
fn the_device_read_steps_within_the_kernel_limit_and_never_answers_eof_for_a_failure() {
    assert!(DEV_IO.contains("let step = if random { KERNEL_RANDOM_MAX.min(MAX_SPAN) } else { MAX_SPAN };"));
    assert!(DEV_IO.contains("(0, Some(Stop::Generator)) => errno::fail(errno::EIO),"));
}
