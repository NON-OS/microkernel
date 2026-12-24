// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The DMA record of the loader over whole machines, held to the rule of
//! the kernel (src/boot/handoff/types/dma_rule.rs).

#[path = "../../src/handoff/exit/lent_memory.rs"]
mod lent_memory;
#[path = "../../src/hardware/acpi/mcfg.rs"]
pub mod mcfg;

/// What mcfg.rs reads the tables of a real machine with.
mod find {
    pub fn find_table(_: u64, _: &[u8; 4]) -> u64 {
        0
    }
}
mod tables {
    pub struct AcpiSdtHeader {
        pub length: u32,
    }
}

use crate::bus_masters_tests::boot_disk_entry::{address, list_boot_disk};
use crate::bus_masters_tests::{addr, Pci, DISPLAY, NVME};
use crate::handoff::kernel_rules::dma_rule::{check, DmaAccepted, DmaRefusal, DmaVerdict};
use crate::handoff::types::DmaHandoff;

pub const FB: (u64, u64) = (0xC000_0000, 1920 * 1080 * 4);
pub const NET: u32 = 0x02;

pub fn accepted(rec: &DmaHandoff, fb: Option<(u64, u64)>) -> DmaAccepted {
    match check(true, rec, fb, false, |_| false) {
        DmaVerdict::Accepted(a) => a,
        other => panic!("{other:?} of {rec:?}"),
    }
}

/// Two displays, a disk and a NIC; the framebuffer is in a 64-bit BAR of the
/// second display.
pub fn two_displays() -> Pci {
    let (igpu, card) = (addr(0, 2, 0), addr(1, 0, 0));
    let mut p = Pci::with(&[
        (igpu, DISPLAY, 0),
        (card, DISPLAY, 0),
        (addr(2, 0, 0), NVME, 0),
        (addr(3, 0, 0), NET, 0),
    ]);
    p.bars.insert(igpu, [0x4, 0x60, 0, 0, 0xE001, 0]);
    p.bars.insert(card, [0xD000_0000, 0xC, 0x61, 0xC000_000C, 0, 0xE101]);
    p
}

#[test]
fn the_display_that_scans_out_keeps_its_bit_and_is_listed_with_its_range() {
    let (p, rec) = two_displays().stop(Some((FB.0 + 0x800, FB.1)));
    assert_eq!(rec.count, 1);
    let m = rec.masters[0];
    assert_eq!((m.segment, m.bus, m.devfn, m.reason), (0, 1, 0, 1));
    assert_eq!((rec.scanout_base, rec.scanout_len), (FB.0, 0x7EA000));
    assert_eq!(p.wrote.len(), 3, "the other display, the disk and the NIC stop");
    assert!(p.wrote.iter().all(|w| w.0 != addr(1, 0, 0)));
    let fb = Some((FB.0 + 0x800, FB.1));
    assert_eq!(accepted(&rec, fb).scanout, Some((FB.0, 0x7EA000)));
}

#[test]
fn a_framebuffer_in_no_bar_leaves_each_display_listed_and_names_no_range() {
    /* Memory the firmware lent a display, below every BAR. */
    let fb = Some((0x7B00_0000, FB.1));
    let (p, rec) = two_displays().stop(fb);
    let listed: Vec<_> =
        rec.masters[..rec.count as usize].iter().map(|m| (m.bus, m.devfn, m.reason)).collect();
    assert_eq!(listed, [(0, 2 << 3, 1), (1, 0, 1)]);
    assert_eq!((rec.scanout_base, rec.scanout_len), (0, 0));
    assert_eq!(accepted(&rec, fb).scanout, None);
    assert_eq!(p.wrote.len(), 2);
}

#[test]
fn memory_the_firmware_set_apart_is_named_with_the_displays_that_may_scan_it() {
    let fb = Some((0x7B00_0010, FB.1));
    let (_, rec) = two_displays().stop_with(fb, |b, l| (b, l) == (0x7B00_0000, 0x7EA000));
    assert_eq!((rec.count, rec.scanout_base, rec.scanout_len), (2, 0x7B00_0000, 0x7EA000));
    assert_eq!(accepted(&rec, fb).scanout, Some((0x7B00_0000, 0x7EA000)));
    /* No display masters the bus, so none is named and no range is either. */
    let mut p = two_displays();
    for at in [addr(0, 2, 0), addr(1, 0, 0)] {
        p.at.get_mut(&at).unwrap()[0] = 0x0003;
    }
    let (_, rec) = p.stop_with(fb, |_, _| true);
    assert_eq!((rec.count, rec.scanout_base, rec.scanout_len), (0, 0, 0));
    accepted(&rec, fb);
}

#[test]
fn a_bar_holds_no_more_than_its_address_is_aligned_to() {
    let gpu = addr(0, 2, 0);
    let owned = |bar: u32, base: u64, size: u64| {
        let mut p = Pci::with(&[(gpu, DISPLAY, 0)]);
        p.bars.insert(gpu, [bar, 0, 0, 0, 0, 0]);
        p.stop(Some((base, size))).1.scanout_len != 0
    };
    assert!(owned(0xC100_0000, 0xC100_0000, 0x100_0000));
    assert!(!owned(0xC100_0000, 0xC100_0000, 0x100_0001));
    assert!(!owned(0xC100_0000, 0xC200_0000, 0x1000));
    assert!(!owned(0xC100_0001, 0xC100_0000, 0x1000), "an I/O BAR");
}

#[test]
fn a_bar_of_64_bits_is_one_place_and_not_two() {
    let above = (0x61_0000_0000, FB.1);
    let (_, rec) = two_displays().stop(Some(above));
    assert_eq!((rec.count, rec.masters[0].bus, rec.scanout_base), (1, 1, above.0));
    /* The high half of the first BAR of the integrated display, read alone. */
    let mut p = two_displays();
    p.bars.insert(addr(0, 2, 0), [0x4, 0x6000_0000, 0, 0, 0, 0]);
    assert_eq!(p.stop(Some((0x6000_0000, 0x1000))).1.scanout_len, 0);
}

#[test]
fn a_nearer_bar_of_another_function_is_the_one_it_lies_in() {
    let mut p = two_displays();
    p.bars.insert(addr(2, 0, 0), [0xC000_0000 | 0x100_0000, 0, 0, 0, 0, 0]);
    let fb = Some((0xC100_0000, 0x1000));
    assert_eq!(p.stop(fb).1.scanout_len, 0);
    let mut p = two_displays();
    p.bars.insert(addr(2, 0, 0), [0xC000_0000 | 0x100_0000, 0, 0, 0, 0, 0]);
    /* Its decoder is off, so what the register holds is no place. */
    p.at.get_mut(&addr(2, 0, 0)).unwrap()[0] = 0x0405;
    assert_eq!(p.stop(fb).1.scanout_len, 0x1000);
}

#[test]
fn a_display_that_scans_out_without_the_bit_is_listed_too() {
    let mut p = two_displays();
    p.at.get_mut(&addr(1, 0, 0)).unwrap()[0] = 0x0003;
    let (_, rec) = p.stop(Some(FB));
    assert_eq!((rec.count, rec.masters[0].bus, rec.masters[0].reason), (1, 1, 1));
    accepted(&rec, Some(FB));
}

#[test]
fn an_endpoint_that_does_not_stop_is_listed_and_the_kernel_keeps_it_out() {
    let mut p = two_displays();
    p.stuck = true;
    let (_, rec) = p.stop(Some(FB));
    let listed: Vec<_> =
        rec.masters[..rec.count as usize].iter().map(|m| (m.bus, m.devfn, m.reason)).collect();
    assert_eq!(listed, [(1, 0, 1), (0, 2 << 3, 2), (2, 0, 2), (3, 0, 2)]);
    assert_eq!(accepted(&rec, Some(FB)).unstopped, 3);
    let hardened = check(true, &rec, Some(FB), true, |_| false);
    assert_eq!(hardened, DmaVerdict::Refused(DmaRefusal::Unstopped));
}

#[test]
fn a_full_record_says_so_and_still_names_the_display() {
    for others in [14, 15, 16, 40] {
        let mut all = vec![(addr(0, 31, 0), DISPLAY, 0)];
        all.extend((0..others).map(|i| (addr(1 + i, 0, 0), NVME, 0)));
        let mut p = Pci::with(&all);
        p.bars.insert(addr(0, 31, 0), [0xC000_0000, 0, 0, 0, 0, 0]);
        p.stuck = true;
        let (_, rec) = p.stop(Some(FB));
        assert_eq!(rec.count as u32, (1 + others).min(16));
        assert_eq!(rec.flags, u8::from(others > 15), "{others}");
        assert_eq!((rec.masters[0].bus, rec.masters[0].reason), (0, 1));
        assert_eq!(accepted(&rec, Some(FB)).entries_trusted, others <= 15);
    }
}

#[test]
fn a_boot_without_a_framebuffer_stops_every_display() {
    for fb in [None, Some((FB.0, 0))] {
        let (p, rec) = two_displays().stop(fb);
        assert_eq!((rec.count, rec.scanout_len, p.wrote.len()), (0, 0, 4));
        accepted(&rec, None);
    }
}

#[test]
fn a_framebuffer_past_the_end_of_memory_names_no_range() {
    let (_, rec) = two_displays().stop(Some((u64::MAX - 0x1000, 0x2000)));
    assert_eq!((rec.scanout_base, rec.scanout_len), (0, 0));
}

#[test]
fn only_memory_reserved_from_end_to_end_is_lent() {
    /* Reserved, NVS right after it, then memory for use; out of order. */
    let map = [(0x3000, 0x5000, 10), (0x5000, 0x9000, 7), (0x1000, 0x3000, 0)];
    let lent = |b, l| lent_memory::lent(map.iter().copied(), b, l);
    assert!(lent(0x1000, 0x4000) && lent(0x2FFF, 2) && lent(0x4FFF, 1));
    assert!(!lent(0x1000, 0x4001) && !lent(0xFFF, 2) && !lent(0x5000, 1));
    assert!(!lent(0x1000, 0) && !lent(u64::MAX, 2) && !lent(0x9000, 1));
    /* Loader and boot memory, unusable memory, MMIO and its ports. */
    for kind in (1..=14).filter(|k| *k != 10) {
        assert!(!lent_memory::lent([(0, 0x1000, kind)].into_iter(), 0, 0x1000), "{kind}");
    }
}

fn mcfg_of(segments: &[u16]) -> Vec<u8> {
    let mut t = vec![0u8; 44];
    for s in segments {
        t.extend_from_slice(&0xE000_0000u64.to_le_bytes());
        t.extend_from_slice(&s.to_le_bytes());
        t.extend_from_slice(&[0, 255, 0, 0, 0, 0]);
    }
    t
}

#[test]
fn a_machine_with_a_second_segment_is_told_from_one_with_the_first_alone() {
    let alone = |s: &[u16]| mcfg::names_segment_0_alone(&mcfg_of(s));
    assert!(alone(&[]) && alone(&[0]) && alone(&[0, 0]));
    assert!(!alone(&[1]) && !alone(&[0, 1]) && !alone(&[0x100]));
    assert!(!mcfg::names_segment_0_alone(&[0; 43]));
}

/// The record of `p` stopped, with `at` as what the loader was read through.
fn from_disk(p: Pci, at: Option<u32>) -> DmaHandoff {
    let (p, mut rec) = p.stop(Some(FB));
    list_boot_disk(&mut rec, &mut |a| p.read(a), at);
    rec
}

/// The places the record gives, with their reasons.
fn listed(rec: &DmaHandoff) -> Vec<(u8, u8, u8)> {
    rec.masters[..rec.count as usize].iter().map(|m| (m.bus, m.devfn, m.reason)).collect()
}

#[test]
fn the_disk_the_loader_was_read_from_is_named_after_the_display() {
    let rec = from_disk(two_displays(), address(0, 2, 0, 0));
    assert_eq!(listed(&rec), [(1, 0, 1), (2, 0, 3)]);
    accepted(&rec, Some(FB));
    assert_eq!(address(0, 0x1F, 0x1F, 2), Some(addr(0x1F, 0x1F, 2)));
}

#[test]
fn a_start_from_no_disk_names_none() {
    let none = [(1, 0, 1)];
    assert_eq!(listed(&from_disk(two_displays(), None)), none, "no function known");
    assert_eq!(listed(&from_disk(two_displays(), address(0, 3, 0, 0))), none, "the network");
    assert_eq!(listed(&from_disk(two_displays(), address(0, 9, 0, 0))), none, "nothing there");
    let mut p = two_displays();
    p.at.insert(addr(0, 20, 0), [0x0407, 0x0C << 24 | 0x0330 << 8, 0]);
    assert_eq!(listed(&from_disk(p, address(0, 0, 20, 0))), none, "a USB stick");
    let mut p = two_displays();
    p.ids.insert(addr(2, 0, 0), 0x9A0B_8086);
    assert_eq!(listed(&from_disk(p, address(0, 2, 0, 0))), none, "behind an Intel VMD");
    for (s, b, d, f) in [(1, 2, 0, 0), (0, 256, 0, 0), (0, 2, 32, 0), (0, 2, 0, 8)] {
        assert_eq!(address(s, b, d, f), None);
    }
}

/// One that did not stop is listed once, as that, and a full record stays the
/// record it was: neither may turn into a record the kernel refuses.
#[test]
fn a_boot_disk_never_spoils_the_record() {
    let mut p = two_displays();
    p.stuck = true;
    let rec = from_disk(p, address(0, 2, 0, 0));
    assert_eq!(listed(&rec), [(1, 0, 1), (0, 2 << 3, 2), (2, 0, 2), (3, 0, 2)]);
    accepted(&rec, Some(FB));
    let mut rec = two_displays().stop(Some(FB)).1;
    rec.count = 16;
    let before = rec;
    list_boot_disk(&mut rec, &mut |a| two_displays().read(a), address(0, 2, 0, 0));
    assert_eq!(rec, before);
}

/// The record is said to be there only when the ports reach every function and
/// the rule of the kernel takes it, and after boot services have ended.
#[test]
fn the_flag_goes_with_a_record_of_every_function() {
    let stop = include_str!("../../src/handoff/exit/stop_devices.rs");
    let at = |s: &str, what: &str| s.find(what).expect(what);
    assert!(at(stop, "if facts.all_reached && taken {") < at(stop, "bh.dma = rec;"));
    assert!(at(stop, "bh.dma = rec;") < at(stop, "bh.flags |= flags::DMA_HANDOFF;"));
    assert!(
        at(stop, "check(true, &rec, facts.fb, false, |_| false)")
            < at(stop, "if facts.all_reached")
    );
    /* The disk is named once every endpoint is stopped, before the check. */
    assert!(
        at(stop, "stop_bus_masters(&mut read")
            < at(stop, "list_boot_disk(&mut rec, &mut read, facts.boot_disk);")
    );
    assert!(at(stop, "list_boot_disk(&mut rec") < at(stop, "check(true, &rec"));
    let run = include_str!("../../src/handoff/exit/orchestrate.rs");
    assert!(at(run, "let dma = dma_facts(") < at(run, "st.exit_boot_services()"));
    assert!(
        at(run, "st.exit_boot_services()") < at(run, "stop_devices(bh_ptr, &dma, &final_mmap)")
    );
    assert!(
        at(run, "stop_devices(bh_ptr, &dma, &final_mmap)") < at(run, "    settle_kernel(kernel);")
    );
}
