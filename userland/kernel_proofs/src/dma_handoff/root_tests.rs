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

//! Host bridges on root buses other than bus 0, as on a machine with a
//! root complex per socket: one is left whatever the record says, and not
//! counted under Hardened, when no bridge's range covers its bus; on a bus
//! a bridge forwards to, or claiming another subclass, or on another
//! segment, it is an endpoint, and the record decides. The kernel's walk
//! and claim check read the root buses the same way.

use super::dma::*;
use super::dma_plan::{action, DmaAction, Endpoint};
use super::dma_root::{bridge_of_chipset, Roots, CLASS_BRIDGE};
use super::dma_rule::{check, DmaAccepted, DmaRefusal, DmaVerdict};
use super::tests::{good, FB};

/// Bus 0x40 and 0x80 are root buses; a root port on bus 0 forwards to 0x01..=0x3F.
fn roots() -> Roots {
    let mut r = Roots::new();
    r.cover(0x01, 0x3F);
    r.cover(0x41, 0x7F);
    r.cover(0, 0x20);
    r.cover(0x90, 0x85);
    r
}

#[test]
fn a_bus_no_bridge_forwards_to_is_a_root_bus() {
    let r = roots();
    for bus in [0x00, 0x40, 0x80, 0x85, 0xFF] {
        assert!(r.root(bus), "{bus:#x}");
    }
    for bus in [0x01, 0x20, 0x3F, 0x41, 0x7F] {
        assert!(!r.root(bus), "{bus:#x}");
    }
}

#[test]
fn only_a_host_bridge_on_a_root_bus_of_segment_0_is_the_chipset() {
    let r = roots();
    let is = |seg, bus, sub| bridge_of_chipset(seg, bus, CLASS_BRIDGE, sub, r.root(bus));
    assert!(is(0, 0x40, 0) && is(0, 0x80, 0) && is(0, 0, 0) && is(0, 0, 1));
    assert!(!is(0, 0x20, 0), "a host bridge class behind a root port");
    assert!(!is(0, 0x40, 1), "an ISA bridge off bus 0");
    assert!(!is(1, 0x40, 0) && !is(1, 0, 0), "another segment");
    assert!(!bridge_of_chipset(0, 0x40, 0x02, 0, true), "another class");
}

fn listed(bus: u8) -> DmaHandoff {
    let mut r = good();
    r.count = 2;
    r.masters[1] =
        DmaMaster { segment: 0, bus, devfn: 0, reason: DMA_REASON_UNSTOPPED, ..r.masters[0] };
    r
}

fn host(bus: u8) -> Endpoint {
    let root = roots().root(bus);
    Endpoint {
        segment: 0,
        bus,
        devfn: 0,
        class: CLASS_BRIDGE,
        subclass: 0,
        header: 0,
        vmd: false,
        root,
    }
}

#[test]
fn a_listed_host_bridge_on_a_root_bus_is_left_and_one_behind_a_port_blocked() {
    let acc = DmaAccepted { entries_trusted: true, unstopped: 1, scanout: None, preboot: 0 };
    assert_eq!(action(&acc, &listed(0x40), &host(0x40), None), DmaAction::Leave);
    assert_eq!(action(&acc, &listed(0x20), &host(0x20), None), DmaAction::Block);
    let isa = Endpoint { subclass: 1, ..host(0x40) };
    assert_eq!(action(&acc, &listed(0x40), &isa, None), DmaAction::Block);
}

#[test]
fn hardened_counts_a_listed_host_bridge_only_off_a_root_bus() {
    let chipset = |(s, b, d): (u16, u8, u8)| {
        d == 0 && bridge_of_chipset(s, b, CLASS_BRIDGE, 0, roots().root(b))
    };
    let DmaVerdict::Accepted(a) = check(true, &listed(0x80), Some(FB), true, chipset) else {
        panic!("refused for a host bridge on a root bus")
    };
    assert_eq!(a.unstopped, 0);
    let refused = check(true, &listed(0x20), Some(FB), true, chipset);
    assert_eq!(refused, DmaVerdict::Refused(DmaRefusal::Unstopped));
}

const CHIPSET: &str = include_str!("../../../../src/boot/handoff/api/chipset.rs");
const WALK: &str = include_str!("../../../../src/arch/x86_64/dma_pass/walk.rs");

fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn the_kernel_reads_root_buses_from_every_bridge_of_segment_0() {
    let c = flat(CHIPSET);
    assert!(c.contains("ifsegment!=0{returnfalse;}letroot=root_bus(bus);"));
    assert!(c.contains("bridge_of_chipset(0,bus,c,s,root)"));
    assert!(c.contains("ifheader&0x7F==1{letbuses=read(bus,devfn,0x18);"));
    assert!(c.contains("roots.cover((buses>>8)asu8,(buses>>16)asu8);"));
    assert!(c.contains("forbusin0..=255u8{fordevicein0..32u8{forfunctionin0..8u8{"));
    assert!(flat(WALK).contains("root:a.segment==0&&crate::boot::handoff::root_bus(a.bus),"));
}
