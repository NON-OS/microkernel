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

//! Every lock, on every machine there is, and the rule behind them: a boot
//! may end up stricter than the build and the menu entry, never looser.

use super::{defaults, laptop, ENTRIES};
use crate::handoff::types::setup as rec;
use crate::setup::machine::{Entry, Machine, Values};
use crate::setup::table::{CONTRAST, DMA, LARGE, SLOTS};

fn machines() -> impl Iterator<Item = Machine> {
    /* Raised belongs to Standard alone, so the rest leave it out. */
    (0u32..512 * 5).filter(|n| *n < 512 || n & 1 << 6 == 0).map(|n| {
        let bit = |b: u32| n & (1 << b) != 0;
        Machine {
            hardened_build: bit(0),
            entry: ENTRIES[(n / 512) as usize],
            raised: bit(6),
            installing: false,
            emulation: bit(7),
            meets_hardened: bit(1),
            floor: bit(8),
            iommu: bit(2),
            from_usb: bit(3),
            starts_cores: bit(4),
            modes: if bit(5) { [true, false, true, false, false] } else { [false; 5] },
            native: (1920, 1080),
        }
    })
}

fn settings() -> impl Iterator<Item = Values> {
    (0u32..2 * 2 * 3 * 2 * 5 * 4 * 5).map(|mut n| {
        let mut take = |of: u32| {
            let v = (n % of) as u8;
            n /= of;
            v
        };
        let mut v = defaults();
        v[rec::POLICY] = take(2);
        v[DMA] = take(2);
        v[rec::NETWORK] = take(3);
        v[rec::USB_DISKS] = take(2);
        v[rec::MODE] = take(5);
        v[rec::ENTRY] = take(4);
        v[rec::CORES] = take(5);
        v
    })
}

fn loader_floor(m: &Machine) -> bool {
    m.hardened_build || m.entry == Entry::Hardened
}

#[test]
fn no_setting_loosens_what_the_build_and_the_entry_fixed() {
    for m in machines() {
        for v in settings() {
            let out = m.effective(&v);
            let policy = out[rec::POLICY] == 1;
            assert!(policy || !loader_floor(&m), "{m:?} {v:?}");
            assert!(policy || v[rec::POLICY] == 0, "a kept Hardened is never dropped");
            let strict = policy || m.raised || m.entry == Entry::AirGapped;
            let dma = if strict { 0 } else { v[DMA].max(m.emulation as u8) };
            assert_eq!(out[DMA], dma, "{m:?} {v:?}");
            let networked = matches!(m.entry, Entry::Standard | Entry::Hardened);
            assert!(networked || out[rec::NETWORK] == rec::NETWORK_OFF);
            assert!(out[rec::NETWORK] <= v[rec::NETWORK]);
            assert!(m.offers(rec::MODE, out[rec::MODE]) || out[rec::MODE] == 0);
        }
    }
}

#[test]
fn what_a_boot_runs_with_is_in_range_and_settles_at_once() {
    for m in machines() {
        for v in settings() {
            let out = m.effective(&v);
            assert_eq!(m.effective(&out), out, "{m:?} {v:?}");
            for slot in 0..rec::CHOICES {
                assert!(out[slot] < rec::LIMITS[slot]);
            }
        }
    }
}

fn why(m: &Machine, slot: usize, v: &Values) -> Option<(u8, &'static [u8])> {
    m.lock(slot, v).map(|l| (l.value, l.why))
}

fn fixed(value: u8, why: &'static [u8]) -> Option<(u8, &'static [u8])> {
    Some((value, why))
}

#[test]
fn an_open_machine_locks_nothing() {
    let (m, v) = (laptop(), defaults());
    for slot in 0..SLOTS {
        assert_eq!(why(&m, slot, &v), None, "slot {slot}");
    }
}

#[test]
fn the_policy_is_locked_by_the_build_the_entry_and_the_machine() {
    let (m, v) = (laptop(), defaults());
    let at = |m: Machine| why(&m, rec::POLICY, &v);
    assert_eq!(at(Machine { hardened_build: true, ..m }), fixed(1, b"Fixed by this build"));
    assert_eq!(at(Machine { entry: Entry::Hardened, ..m }), fixed(1, b"Chosen in the boot menu"));
    let needs = fixed(0, b"Hardened needs Secure Boot, a TPM and an IOMMU");
    assert_eq!(at(Machine { meets_hardened: false, ..m }), needs);
    assert_eq!(at(Machine { iommu: false, ..m }), needs);
    let floor = fixed(0, b"Hardened needs the rollback floor kept in the TPM");
    assert_eq!(at(Machine { floor: false, ..m }), floor);
}

#[test]
fn a_kept_hardened_can_be_taken_off_a_machine_that_no_longer_meets_it() {
    let m = Machine { meets_hardened: false, floor: false, ..laptop() };
    let mut v = defaults();
    v[rec::POLICY] = 1;
    assert_eq!(why(&m, rec::POLICY, &v), None);
    assert_eq!(m.effective(&v)[rec::POLICY], 1, "until then it holds");
}

#[test]
fn dma_off_is_refused_where_it_may_never_be() {
    let m = Machine { iommu: false, ..laptop() };
    let mut v = defaults();
    let entry = |entry| Machine { entry, ..m };
    assert_eq!(why(&entry(Entry::Hardened), DMA, &v), fixed(0, b"Hardened never turns it off"));
    assert_eq!(why(&entry(Entry::AirGapped), DMA, &v), fixed(0, b"Air-Gapped never turns it off"));
    let build = Machine { hardened_build: true, ..m };
    assert_eq!(why(&build, DMA, &v), fixed(0, b"Hardened never turns it off"));
    let raised = Machine { raised: true, ..m };
    assert_eq!(why(&raised, DMA, &v), fixed(0, b"Hardened never turns it off"));
    v[rec::POLICY] = 1;
    assert_eq!(why(&m, DMA, &v), fixed(0, b"Hardened never turns it off"));
    v[rec::POLICY] = 0;
    let emulation = Machine { emulation: true, ..m };
    assert_eq!(why(&emulation, DMA, &v), fixed(1, b"Fixed by this emulation build"));
}

/// The installer writes the disk a person names, so the entry that opens it
/// is not held to a choice that would refuse it.
#[test]
fn an_install_waits_out_the_choice_to_keep_nothing() {
    let m = Machine { installing: true, ..laptop() };
    let mut v = defaults();
    v[rec::STORAGE] = 1;
    assert_eq!(why(&m, rec::STORAGE, &v), fixed(0, b"Install N\xD8NOS writes to a disk"));
    assert_eq!(m.effective(&v)[rec::STORAGE], 0);
    assert_eq!(laptop().effective(&v)[rec::STORAGE], 1);
}

#[test]
fn the_other_locks_name_their_reason() {
    let (m, v) = (laptop(), defaults());
    for e in [Entry::Safe, Entry::AirGapped, Entry::Recovery] {
        let l = why(&Machine { entry: e, ..m }, rec::NETWORK, &v);
        assert_eq!(l, fixed(0, b"The chosen menu entry has no network"));
    }
    let usb = Machine { from_usb: true, ..m };
    assert_eq!(why(&usb, rec::USB_DISKS, &v), fixed(0, b"N\xD8NOS started from a USB disk"));
    let safe = Machine { entry: Entry::Safe, ..m };
    assert_eq!(why(&safe, rec::SOUND, &v), fixed(1, b"Safe Mode starts no sound"));
    let arm = Machine { starts_cores: false, ..m };
    assert_eq!(why(&arm, rec::CORES, &v), fixed(0, b"The firmware starts the cores"));
    let build = Machine { hardened_build: true, ..m };
    assert_eq!(why(&build, rec::ENTRY, &v), fixed(0, b"Fixed by this build"));
}

#[test]
fn with_no_display_every_display_line_is_locked_as_it_is() {
    let m = Machine { modes: [false; 5], ..laptop() };
    let mut v = defaults();
    (v[LARGE], v[CONTRAST]) = (1, 0);
    assert_eq!(why(&m, rec::MODE, &v), fixed(0, b"The firmware offers no display mode"));
    for (slot, kept) in [(LARGE, 1), (CONTRAST, 0)] {
        assert_eq!(why(&m, slot, &v), fixed(kept, b"There is no display"));
    }
}
