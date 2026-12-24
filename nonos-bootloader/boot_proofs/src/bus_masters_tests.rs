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

//! After the firmware lets go, no endpoint but the display that scans out and
//! an Intel VMD masters the bus.

#[path = "../../src/handoff/exit/boot_disk_entry.rs"]
pub mod boot_disk_entry;
#[path = "../../src/handoff/exit/bus_masters.rs"]
mod bus_masters;
#[path = "../../src/handoff/exit/dma_record.rs"]
mod dma_record;
#[path = "../../src/handoff/exit/endpoints.rs"]
mod endpoints;
#[path = "../../../src/hardware/inventory/vmd.rs"]
mod inventory;
#[path = "../../src/handoff/exit/scanout_owner.rs"]
mod scanout_owner;
#[path = "../../src/handoff/exit/vmd.rs"]
pub mod vmd;

use crate::handoff::types::{DmaHandoff, DMA_REASON_UNSTOPPED};
use bus_masters::stop_bus_masters;
use std::cell::RefCell;
use std::collections::HashMap;

/// Function address to command and status, class, header; what was written.
#[derive(Default)]
pub struct Pci {
    pub at: HashMap<u32, [u32; 3]>,
    pub wrote: Vec<(u32, u32)>,
    /// The ids of a function, where they matter.
    pub ids: HashMap<u32, u32>,
    pub bars: HashMap<u32, [u32; 6]>,
    pub stuck: bool,
}

pub fn addr(bus: u32, device: u32, function: u32) -> u32 {
    1 << 31 | bus << 16 | device << 11 | function << 8
}

impl Pci {
    pub fn with(functions: &[(u32, u32, u32)]) -> Self {
        let at = functions.iter().map(|&(a, class, header)| {
            // Status bits set, I/O, memory and bus mastering on.
            (a, [0xFFFF_0407, class << 24 | 0x0102, header << 16])
        });
        Pci { at: at.collect(), ..Self::default() }
    }

    /// Without a framebuffer: how many stayed on.
    fn run(self) -> (Self, usize) {
        let (p, rec) = self.stop(None);
        assert_eq!((rec.scanout_base, rec.scanout_len), (0, 0));
        assert!(rec.masters[..rec.count as usize].iter().all(|m| m.reason == DMA_REASON_UNSTOPPED));
        (p, rec.count as usize)
    }

    pub fn stop(self, fb: Option<(u64, u64)>) -> (Self, DmaHandoff) {
        self.stop_with(fb, |_, _| false)
    }

    /// What configuration space reads at `a`.
    pub fn read(&self, a: u32) -> u32 {
        let Some(f) = self.at.get(&(a & !0xFF)) else { return !0 };
        match a & 0xFF {
            0 => *self.ids.get(&a).unwrap_or(&0x1234_8086),
            4 => f[0],
            8 => f[1],
            12 => f[2],
            bar @ 0x10..=0x24 => {
                self.bars.get(&(a & !0xFF)).map_or(0, |b| b[(bar as usize - 0x10) / 4])
            }
            other => panic!("read of {other:x}"),
        }
    }

    pub fn stop_with(
        self,
        fb: Option<(u64, u64)>,
        lent: impl Fn(u64, u64) -> bool,
    ) -> (Self, DmaHandoff) {
        let pci = RefCell::new(self);
        let rec = stop_bus_masters(
            &mut |a| pci.borrow().read(a),
            &mut |a, v| {
                let mut p = pci.borrow_mut();
                assert_eq!(a & 0xFF, 4, "only the command register");
                p.wrote.push((a & !0xFF, v));
                if !p.stuck {
                    p.at.get_mut(&(a & !0xFF)).unwrap()[0] = v;
                }
            },
            fb,
            lent,
            0,
        );
        (pci.into_inner(), rec)
    }
}

pub const NVME: u32 = 0x01;
pub const DISPLAY: u32 = 0x03;
const BRIDGE: u32 = 0x06;

#[test]
fn an_endpoint_stops_and_keeps_its_decoders_and_status() {
    let (last, function) = (addr(255, 31, 0), addr(0, 2, 7));
    let (p, on) =
        Pci::with(&[(last, NVME, 0), (addr(0, 2, 0), NVME, 0x80), (function, 2, 0)]).run();
    assert_eq!(on, 0);
    assert_eq!(p.wrote.len(), 3);
    assert!(p.wrote.iter().any(|w| w.0 == last) && p.wrote.iter().any(|w| w.0 == function));
    // The status half is written as zero: a one there would clear a bit.
    assert!(p.wrote.iter().all(|w| w.1 == 0x0403));
}

#[test]
fn a_bridge_is_left_alone() {
    // A host bridge has the header of an endpoint, and its bit is fixed on.
    let bridges = [(addr(0, 28, 0), 0x08, 1), (addr(0, 0, 0), BRIDGE, 0)];
    let mut p = Pci::with(&bridges);
    p.stuck = true;
    let (p, on) = p.run();
    assert!(p.wrote.is_empty() && on == 0);
}

/// On both, the bit of the bridges is fixed on, and the LPC bridge shares an
/// isolation group with the SATA controller: listed, it would take the disks
/// along.
#[test]
fn a_chipset_bridge_with_the_bit_fixed_on_is_never_listed() {
    /* Intel: host, LPC, SATA, SMBus. AMD: host, SMBus, LPC, SATA. */
    let intel = [(0, 0, 0x0600), (31, 0, 0x0601), (31, 2, 0x0106), (31, 3, 0x0C05)];
    let amd = [(0, 0, 0x0600), (0x14, 0, 0x0C05), (0x14, 3, 0x0601), (0x11, 0, 0x0106)];
    for machine in [intel, amd] {
        let at = |i: usize| addr(0, machine[i].0, machine[i].1);
        let mut p = Pci::default();
        for (i, (device, _, class)) in machine.into_iter().enumerate() {
            let many = machine.iter().filter(|f| f.0 == device).count() > 1;
            p.at.insert(at(i), [0x0407, class << 16, u32::from(many) << 23]);
        }
        /* Every bit is fixed on, so a function that is asked is listed. */
        p.stuck = true;
        let (p, rec) = p.stop(None);
        let bridge = |f: &&(u32, u32, u32)| f.2 >> 8 == 0x06;
        let mut asked: Vec<_> =
            machine.iter().filter(|f| !bridge(f)).map(|f| addr(0, f.0, f.1)).collect();
        asked.sort();
        assert_eq!(p.wrote.iter().map(|w| w.0).collect::<Vec<_>>(), asked);
        let listed = &rec.masters[..rec.count as usize];
        let listed: Vec<_> = listed.iter().map(|m| (m.bus, m.devfn)).collect();
        assert_eq!(listed, asked.iter().map(|a| (0, (a >> 8) as u8)).collect::<Vec<_>>());
    }
}

/// The kernel spares the host and ISA bridges of bus 0 alone, so any other
/// function with the header of an endpoint is stopped, bridge by class or not.
#[test]
fn a_bridge_by_class_alone_is_stopped_off_bus_0_or_of_another_kind() {
    let kind = |at, class_word: u32| {
        let mut p = Pci::with(&[(at, BRIDGE, 0)]);
        p.at.get_mut(&at).unwrap()[1] = class_word << 16;
        p.stuck = true;
        p.run().1
    };
    assert_eq!((kind(addr(0, 0, 0), 0x0600), kind(addr(0, 31, 0), 0x0601)), (0, 0));
    assert_eq!((kind(addr(0, 7, 0), 0x0680), kind(addr(0, 7, 0), 0x0602)), (1, 1));
    assert_eq!((kind(addr(0x80, 0, 0), 0x0600), kind(addr(1, 0, 0), 0x0601)), (1, 1));
}

#[test]
fn a_single_function_device_is_not_asked_for_more() {
    // Such a device may answer every function number with its own registers.
    let ghosts = [(addr(0, 3, 0), NVME, 0), (addr(0, 3, 1), NVME, 0)];
    assert_eq!(Pci::with(&ghosts).run().0.wrote.len(), 1);
}

#[test]
fn a_bit_that_stays_on_is_counted() {
    let mut p = Pci::with(&[(addr(0, 3, 0), NVME, 0), (addr(4, 0, 0), 2, 0)]);
    p.stuck = true;
    assert_eq!(p.run().1, 2);
}

#[test]
fn an_intel_vmd_keeps_the_way_to_the_disks_behind_it() {
    const RAID: u32 = 0x01;
    for id in inventory::INTEL_VMD_DEVICE_IDS {
        let (vmd, nic) = (addr(0, 14, 0), addr(0, 3, 0));
        let mut p = Pci::with(&[(vmd, RAID, 0), (nic, 2, 0)]);
        p.ids.insert(vmd, u32::from(id) << 16 | 0x8086);
        let (p, on) = p.run();
        assert_eq!((p.wrote.iter().map(|w| w.0).collect::<Vec<_>>(), on), (vec![nic], 0), "{id:x}");
    }
}

#[test]
fn the_ids_of_a_vmd_are_the_ones_of_the_kernel() {
    for device in 0..=u16::MAX {
        for vendor in [0x8086, 0x1022] {
            let id = u32::from(device) << 16 | u32::from(vendor);
            assert_eq!(vmd::is_intel_vmd(id), inventory::is_intel_vmd(vendor, device), "{id:x}");
        }
    }
}
