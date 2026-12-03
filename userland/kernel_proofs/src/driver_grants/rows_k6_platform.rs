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

//! K6c's row for the platform's windows: a BAR is what the device says it
//! is, so a device that reports the IOAPIC, the HPET, the TPM, the local
//! APIC or a page of ECAM as its BAR must not get those pages mapped into
//! its driver. The ranges come from forbidden_platform_rule.rs, the same
//! file the kernel gathers them with; the refusal is forbidden.rs's.

extern crate alloc;

use alloc::vec::Vec;

use super::mmio_forbidden::touches;
use super::mmio_forbidden_platform::{push, Ecam, Platform, INTERRUPT_WINDOW, TPM_WINDOW};

const IOAPIC: u64 = 0xFEC0_0000;
const HPET: u64 = 0xFED0_0000;
const ECAM: Ecam = Ecam { base: 0xB000_0000, start_bus: 0, end_bus: 0xFF };

fn qemu_q35() -> Vec<(u64, u64)> {
    let mut out = Vec::new();
    let p = Platform {
        lapic: Some(0xFEE0_0900),
        madt_lapic: Some(0xFEE0_0000),
        ioapics: &[IOAPIC],
        hpet: Some(HPET),
        ecam: &[ECAM],
    };
    push(&p, &mut out);
    out
}

#[test]
fn a_bar_reported_over_a_platform_window_is_refused() {
    let f = qemu_q35();
    assert!(touches(IOAPIC, IOAPIC + 0x1000, &f), "the IOAPIC");
    assert!(touches(HPET, HPET + 0x1000, &f), "the HPET");
    assert!(touches(0xFEE0_0000, 0xFEE0_1000, &f), "the local APIC");
    assert!(touches(0xFED4_0000, 0xFED4_1000, &f), "TPM locality 0");
    assert!(touches(0xFED4_4000, 0xFED4_5000, &f), "TPM locality 4");
    assert!(touches(0xB000_0000, 0xB000_1000, &f), "bus 0 device 0 in ECAM");
    assert!(touches(0xBFF0_0000, 0xC000_0000, &f), "bus 255 in ECAM");
    assert!(touches(0xAFFF_F000, 0xB000_1000, &f), "a BAR straddling ECAM's start");
}

#[test]
fn a_real_bar_beside_them_is_not() {
    let f = qemu_q35();
    assert!(!touches(0xFEBC_0000, 0xFEBE_0000, &f), "e1000's BAR on q35");
    assert!(!touches(0xC000_0000, 0xC000_1000, &f), "the page past ECAM");
    assert!(!touches(0xFED4_5000, 0xFED4_6000, &f), "the page past the TPM");
    assert!(!touches(0xFEC0_1000, 0xFEC0_2000, &f), "the page past the IOAPIC");
    assert!(!touches(0x8000_0000_0000, 0x8000_0001_0000, &f), "a 64-bit BAR high up");
}

#[test]
fn the_fixed_windows_hold_without_any_table() {
    let mut f = Vec::new();
    push(&Platform::default(), &mut f);
    assert!(f.contains(&INTERRUPT_WINDOW) && f.contains(&TPM_WINDOW));
    assert!(touches(0xFEE0_0000, 0xFEE0_1000, &f), "the default LAPIC page with no MADT");
    assert!(touches(0xFEEF_F000, 0xFEF0_0000, &f), "the interrupt range's last page");
}

#[test]
fn an_ecam_segment_that_starts_above_bus_0_covers_only_its_buses() {
    let mut f = Vec::new();
    let seg = Ecam { base: 0xE000_0000, start_bus: 0x80, end_bus: 0x81 };
    push(&Platform { ecam: &[seg], ..Platform::default() }, &mut f);
    assert!(!touches(0xE000_0000, 0xE800_0000, &f), "below its first bus");
    assert!(touches(0xE800_0000, 0xE800_1000, &f), "its first bus");
    assert!(touches(0xE81F_F000, 0xE820_0000, &f), "the end of its last bus");
    assert!(!touches(0xE820_0000, 0xE820_1000, &f), "past its last bus");
}

#[test]
fn a_hostile_table_cannot_wrap_a_window_away() {
    let mut f = Vec::new();
    let seg = Ecam { base: u64::MAX - 0xFFF, start_bus: 0, end_bus: 0xFF };
    let top = [u64::MAX];
    push(&Platform { ecam: &[seg], ioapics: &top, hpet: Some(u64::MAX), ..Platform::default() }, &mut f);
    for &(lo, hi) in &f {
        assert!(lo <= hi, "no inverted range: {lo:#x}..{hi:#x}");
    }
    assert!(touches(u64::MAX - 0xFFF, u64::MAX, &f), "the top page is still refused");
}
