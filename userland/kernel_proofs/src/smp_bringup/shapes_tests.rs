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

//! The AP plan over the machine shapes bring-up must stand: one CPU to
//! well past MAX_CPUS, ids dense or sparse, the boot CPU anywhere, x2APIC
//! ids past 255 with the APIC in either mode.

use super::madt_plan::MadtCpu;
use super::madt_support::{lapic, run, x2};
use std::collections::BTreeSet;

const MAX: usize = 256;

/// `n` processors with ids `stride` apart, x2APIC entries from 255 on as
/// firmware writes them; the boot CPU is the one at `bsp`.
fn machine(n: u32, stride: u32) -> Vec<MadtCpu> {
    (0..n).map(|i| i * stride).map(|id| if id < 0xFF { lapic(id) } else { x2(id) }).collect()
}

#[test]
fn every_size_starts_each_ap_once_and_never_past_the_limit() {
    for n in [1u32, 2, 4, 64, 255, 256, 257, 300, 1024] {
        for stride in [1u32, 2, 4] {
            let e = machine(n, stride);
            let bsp = (n / 2) * stride;
            let (aps, c) = run(&e, bsp, true, MAX);
            let set: BTreeSet<u32> = aps.iter().copied().collect();
            assert_eq!(set.len(), aps.len(), "{n} CPUs: an id started twice");
            assert!(!set.contains(&bsp), "{n} CPUs: the boot CPU started as an AP");
            assert_eq!(aps.len(), (n as usize - 1).min(MAX - 1), "{n} CPUs stride {stride}");
            assert_eq!(c.over_limit, (n as usize - 1).saturating_sub(MAX - 1));
            assert_eq!(c.accepted + 1 <= MAX, true);
        }
    }
}

#[test]
fn ids_past_255_wait_for_x2apic_mode_and_are_counted_otherwise() {
    let e = machine(300, 1);
    let (aps, c) = run(&e, 0, false, MAX);
    assert!(aps.iter().all(|&id| id <= 0xFE), "xAPIC mode reaches no id past 0xFE");
    assert_eq!(aps.len(), 0xFE, "ids 1 to 0xFE");
    assert_eq!(c.unaddressable, 300 - 0xFF, "every id from 0xFF on, named");
    let (aps, _) = run(&e, 0, true, MAX);
    assert_eq!(aps.len(), MAX - 1);
    assert!(aps.contains(&0xFF) && aps.contains(&0xFE), "0xFF is an id in an x2APIC entry");
}

#[test]
fn a_boot_cpu_with_a_high_id_is_never_counted_against_the_limit() {
    let e = machine(300, 1);
    let (aps, c) = run(&e, 299, true, MAX);
    assert_eq!(aps.len(), MAX - 1);
    assert!(!aps.contains(&299));
    assert_eq!(c.over_limit, 299 - (MAX - 1));
}
