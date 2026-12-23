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

//! After the firmware lets go, no endpoint but a display masters the bus.

#[path = "../../src/handoff/exit/bus_masters.rs"]
mod bus_masters;

use bus_masters::bus_masters_off;
use std::cell::RefCell;
use std::collections::HashMap;

/// Function address to command and status, class, header; what was written.
#[derive(Default)]
struct Pci {
    at: HashMap<u32, [u32; 3]>,
    wrote: Vec<(u32, u32)>,
    stuck: bool,
}

fn addr(bus: u32, device: u32, function: u32) -> u32 {
    1 << 31 | bus << 16 | device << 11 | function << 8
}

impl Pci {
    fn with(functions: &[(u32, u32, u32)]) -> Self {
        let at = functions.iter().map(|&(a, class, header)| {
            // Status bits set, I/O, memory and bus mastering on.
            (a, [0xFFFF_0407, class << 24 | 0x0102, header << 16])
        });
        Pci { at: at.collect(), ..Self::default() }
    }

    fn run(self) -> (Self, usize) {
        let pci = RefCell::new(self);
        let on = bus_masters_off(
            &mut |a| match pci.borrow().at.get(&(a & !0xFF)) {
                None => !0,
                Some(f) => match a & 0xFF {
                    0 => 0x1234_8086,
                    4 => f[0],
                    8 => f[1],
                    12 => f[2],
                    other => panic!("read of {other:x}"),
                },
            },
            &mut |a, v| {
                let mut p = pci.borrow_mut();
                assert_eq!(a & 0xFF, 4, "only the command register");
                p.wrote.push((a & !0xFF, v));
                if !p.stuck {
                    p.at.get_mut(&(a & !0xFF)).unwrap()[0] = v;
                }
            },
        );
        (pci.into_inner(), on)
    }
}

const NVME: u32 = 0x01;
const DISPLAY: u32 = 0x03;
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
fn a_display_and_a_bridge_are_left_alone() {
    // A host bridge has the header of an endpoint, and its bit is fixed on.
    let bridges = [(addr(0, 28, 0), 0x08, 1), (addr(0, 0, 0), BRIDGE, 0)];
    let mut p = Pci::with(&[&bridges[..], &[(addr(0, 2, 0), DISPLAY, 0)]].concat());
    p.stuck = true;
    let (p, on) = p.run();
    assert!(p.wrote.is_empty() && on == 0);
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
