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

//! What an accepted record does to each endpoint, and where the scanout is
//! mapped, with the RMRRs of its owner.

use super::dma::*;
use super::dma_plan::{action, DmaAction, Endpoint, CLASS_BRIDGE};
use super::dma_rule::DmaAccepted;
use super::dma_scanout::{domain_ranges, inside_one, scanout_mapping, ScanoutPlace};
use super::tests::{good, master};

fn ep(bus: u8, class: u8) -> Endpoint {
    let (segment, devfn, subclass, header, vmd, root) = (0, 0x10, 0, 0, false, false);
    Endpoint { segment, bus, devfn, class, subclass, header, vmd, root }
}

fn acc(trusted: bool) -> DmaAccepted {
    DmaAccepted { entries_trusted: trusted, unstopped: 0, scanout: None, preboot: 0 }
}

const NIC: u8 = 0x02;
const DISPLAY: u8 = 0x03;

#[test]
fn bridges_and_the_chipset_are_left_when_unlisted() {
    let r = good();
    for header in [0x01u8, 0x81, 0x02] {
        let e = Endpoint { header, ..ep(9, NIC) };
        assert_eq!(action(&acc(true), &r, &e, None), DmaAction::Leave, "header {header:#x}");
        assert_eq!(action(&acc(false), &r, &e, None), DmaAction::Leave, "header {header:#x}");
    }
    let host = Endpoint { devfn: 0, ..ep(0, CLASS_BRIDGE) };
    assert_eq!(action(&acc(true), &r, &host, None), DmaAction::Leave);
    assert_eq!(
        action(&acc(false), &r, &host, None),
        DmaAction::Leave,
        "a host bridge under overflow"
    );
}

#[test]
fn a_listed_scanout_is_left_an_unstopped_one_blocked_and_the_rest_stopped() {
    let mut r = good();
    r.count = 2;
    r.masters[1] = master(4, DMA_REASON_UNSTOPPED);
    assert_eq!(action(&acc(true), &r, &ep(0, DISPLAY), None), DmaAction::Leave);
    assert_eq!(action(&acc(true), &r, &ep(4, NIC), None), DmaAction::Block);
    assert_eq!(action(&acc(true), &r, &ep(7, NIC), None), DmaAction::Stop, "not listed");
    let other_seg = Endpoint { segment: 1, ..ep(4, NIC) };
    assert_eq!(action(&acc(true), &r, &other_seg, None), DmaAction::Stop, "another segment");
    r.count = 1;
    assert_eq!(
        action(&acc(true), &r, &ep(4, NIC), None),
        DmaAction::Stop,
        "past count is not listed"
    );
}

#[test]
fn overflow_blocks_all_but_the_framebuffer_owner() {
    let r = good();
    let owner = Some((0, 0, 0x10));
    assert_eq!(action(&acc(false), &r, &ep(0, DISPLAY), owner), DmaAction::Leave);
    assert_eq!(action(&acc(false), &r, &ep(0, DISPLAY), None), DmaAction::Block, "owner unknown");
    assert_eq!(action(&acc(false), &r, &ep(5, NIC), owner), DmaAction::Block);
    assert_eq!(
        action(&acc(false), &r, &ep(1, DISPLAY), owner),
        DmaAction::Block,
        "a listed display"
    );
}

#[test]
fn the_scanout_is_mapped_only_in_ram_or_reserved_memory() {
    let s = Some((0x8000_0000, 0x40_0000));
    assert_eq!(scanout_mapping(s, ScanoutPlace::RamOrReserved), s);
    assert_eq!(scanout_mapping(s, ScanoutPlace::OwnBar), None, "a discrete card's own BAR");
    assert_eq!(scanout_mapping(s, ScanoutPlace::Elsewhere), None);
    assert_eq!(scanout_mapping(None, ScanoutPlace::RamOrReserved), None);
}

#[test]
fn inside_one_is_whole_containment() {
    let spans = [(0x1000, 0x3000), (0x10_0000, 0x1000)];
    assert!(inside_one(0x1000, 0x3000, &spans) && inside_one(0x2000, 0x1000, &spans));
    assert!(!inside_one(0x3000, 0x2000, &spans), "across the end");
    assert!(!inside_one(0x0, 0x2000, &spans), "across the start");
    assert!(!inside_one(0x5000, 0x1000, &spans), "in the gap");
    assert!(!inside_one(0x2000, 0, &spans), "empty");
    assert!(!inside_one(u64::MAX - 0x10, 0x20, &[(0, u64::MAX)]), "wraps");
}

#[test]
fn the_domain_maps_every_rmrr_and_the_scanout_once() {
    let mut out = [(0u64, 0u64); 4];
    let rmrr = [(0x7B00_0000, 0x80_0000), (0, 0)];
    let n = domain_ranges(&rmrr, Some((0x8000_0000, 0x40_0000)), &mut out);
    assert_eq!(&out[..n], &[(0x7B00_0000, 0x80_0000), (0x8000_0000, 0x40_0000)]);
    let n = domain_ranges(&rmrr, Some((0x7B10_0000, 0x1000)), &mut out);
    assert_eq!(
        &out[..n],
        &[(0x7B00_0000, 0x80_0000)],
        "a scanout inside an RMRR is not mapped twice"
    );
    let n = domain_ranges(&[], None, &mut out);
    assert_eq!(n, 0);
    let mut one = [(0u64, 0u64); 1];
    let n = domain_ranges(&rmrr, Some((0x8000_0000, 0x1000)), &mut one);
    assert_eq!(n, 1, "never past the room given");
}
