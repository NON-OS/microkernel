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

use super::leaves::Leaves;
use super::steal_rule::{area_of, features_leaf, msr_value, offers, read, MSR_STEAL_TIME};
use super::wait_said::{late, line, said, whose, Late, Reading, Whose};

fn sig(s: &[u8; 12]) -> [u32; 3] {
    let w = |i: usize| u32::from_le_bytes([s[i], s[i + 1], s[i + 2], s[i + 3]]);
    [w(0), w(4), w(8)]
}

fn leaves(max: u32, base: &[u8; 12], alt: &[u8; 12]) -> Leaves {
    Leaves { present: true, max, sig: sig(base), interface: 0, alt: sig(alt) }
}

const NONE: [u8; 12] = [0; 12];

#[test]
fn the_features_of_kvm_are_read_where_kvm_signs() {
    assert_eq!(features_leaf(&leaves(0x4000_0001, b"KVMKVMKVM\0\0\0", &NONE)), Some(0x4000_0001));
    assert_eq!(
        features_leaf(&leaves(0x4000_0000, b"KVMKVMKVM\0\0\0", &NONE)),
        None,
        "no leaf past the base"
    );
    // Hyper-V enlightenments on: KVM moves to the alternate range.
    assert_eq!(
        features_leaf(&leaves(0x4000_000B, b"Microsoft Hv", b"KVMKVMKVM\0\0\0")),
        Some(0x4000_0101)
    );
    assert_eq!(features_leaf(&leaves(0x4000_0001, b"TCGTCGTCGTCG", &NONE)), None);
    assert_eq!(
        features_leaf(&leaves(0x0000_000D, b"KVMKVMKVM\0\0\0", &NONE)),
        None,
        "a max below the base"
    );
    assert_eq!(
        features_leaf(&Leaves { present: false, ..leaves(0x4000_0001, b"KVMKVMKVM\0\0\0", &NONE) }),
        None
    );
}

#[test]
fn the_record_is_named_by_its_feature_bit_and_its_msr() {
    assert!(offers(1 << 5));
    assert!(!offers(!(1 << 5)));
    assert_eq!(MSR_STEAL_TIME, 0x4b56_4d03);
    assert_eq!(msr_value(0x7f00_0040), Some(0x7f00_0041));
    assert_eq!(msr_value(0x7f00_0020), None, "off a 64-byte boundary");
    assert_eq!(msr_value(0), None);
}

#[test]
fn each_cpu_has_its_record_in_the_one_page() {
    assert_eq!(area_of(0), Some(0));
    assert_eq!(area_of(1), Some(64));
    assert_eq!(area_of(63), Some(4032));
    assert_eq!(area_of(64), None);
}

#[test]
fn a_record_is_taken_only_once_settled() {
    assert_eq!(read(|| (4, 99, 4), 8), Some(99));
    let mut seen = [(3, 1, 3), (4, 2, 6), (6, 3, 6)].into_iter();
    assert_eq!(read(|| seen.next().unwrap(), 8), Some(3), "odd, then changed, then settled");
    let mut n = 0;
    assert_eq!(
        read(
            || {
                n += 1;
                (1, 7, 1)
            },
            8
        ),
        None
    );
    assert_eq!(n, 8, "read again a bounded number of times");
}

const MS: u64 = 1_000_000;

fn reading(woken_ms: u64, ran_ms: u64, stolen_ms: Option<u64>) -> Reading {
    Reading {
        deadline_ms: 100,
        woken_ns: woken_ms * MS,
        ran_ns: ran_ms * MS,
        slept_cpu: 1,
        ran_cpu: 2,
        stolen_ns: stolen_ms.map(|s| s * MS),
    }
}

#[test]
fn lateness_is_split_into_the_wake_and_the_wait_to_run() {
    assert_eq!(
        late(&reading(102, 177, Some(70))),
        Late { woken_ms: 2, queued_ms: 75, stolen_ms: Some(70) }
    );
    // Woken on time: all of it was the wait to run.
    assert_eq!(
        late(&reading(100, 160, None)),
        Late { woken_ms: 0, queued_ms: 60, stolen_ms: None }
    );
    // A wake before the deadline counts nothing early; the run counts from the deadline.
    assert_eq!(late(&reading(90, 130, None)), Late { woken_ms: 0, queued_ms: 30, stolen_ms: None });
}

#[test]
fn only_a_wait_past_the_bound_is_said() {
    assert!(!said(&late(&reading(100, 110, None))));
    assert!(said(&late(&reading(100, 111, None))));
    assert!(said(&late(&reading(111, 111, None))));
}

#[test]
fn the_host_is_named_when_it_held_the_cpu_for_half_the_lateness() {
    assert_eq!(whose(&late(&reading(102, 177, Some(70)))), Whose::Host);
    assert_eq!(whose(&late(&reading(100, 160, Some(30)))), Whose::Host, "half is enough");
    assert_eq!(whose(&late(&reading(100, 160, Some(29)))), Whose::Guest);
    assert_eq!(whose(&late(&reading(100, 160, None))), Whose::Unread);
}

#[test]
fn the_line_says_each_part_and_whose_it_was() {
    assert_eq!(
        line(7, &reading(102, 177, Some(70))),
        b"[SCHED] timed wait of pid 7 ran 77 ms past its deadline: woken 2 ms late on cpu 1, \
then 75 ms to run on cpu 2; the host held cpu 1 for 70 ms of it (the host)"
    );
    assert_eq!(
        line(12, &reading(100, 160, Some(0))),
        b"[SCHED] timed wait of pid 12 ran 60 ms past its deadline: woken 0 ms late on cpu 1, \
then 60 ms to run on cpu 2; the host held cpu 1 for 0 ms of it (not the host)"
    );
    assert_eq!(
        line(3, &reading(140, 140, None)),
        b"[SCHED] timed wait of pid 3 ran 40 ms past its deadline: woken 40 ms late on cpu 1, \
then 0 ms to run on cpu 2; no steal record"
    );
}
