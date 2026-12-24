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

//! A keyboard and a mouse below a hub, parked with the host and the
//! keyboard claimed by driver.usb_hid0, when the hub is pulled off its
//! root port. Every slot the hub walk held is given back to a host that
//! keeps the virtual ports in nonos_usb_virt, as the xHCI driver does: the
//! unclaimed mouse goes at once; the claimed keyboard's port stays listed
//! and reads disconnected in every listing, not only the first, so the
//! HID driver forgets it and lets its keys up whichever caller lists the
//! ports first; once the HID driver gives its own slot back, both slots go
//! and the port with them.

use nonos_usb_hub::{park_body, roots, Parker, SPEED_HIGH, SPEED_LOW};
use nonos_usb_virt::{parse_park, port_entry, Disable, Virt};

use crate::fake::{root_hub, walk, Device, Fake, HubModel, Kind};

const ROOT: u8 = 3;
/// PORTSC's connected bit and connect change bit, as listed.
const CONNECTED: u32 = 1 << 0;
const CONNECT_CHANGE: u32 = 1 << 17;
/// The slot driver.usb_hid0 claims the keyboard's port with.
const HID_SLOT: u8 = 20;

fn portsc(v: &Virt, vport: u8) -> Option<u32> {
    let p = v.at(vport)?;
    let e = port_entry(vport, p, 2);
    Some(u32::from_le_bytes([e[4], e[5], e[6], e[7]]))
}

/// One PORT_STATUS answered: each virtual port's PORTSC, then the
/// change bits cleared, as the xHCI driver's listing does.
fn listing(v: &mut Virt) -> Vec<(u8, u32)> {
    let out = v.entries().map(|(n, _)| n).collect::<Vec<_>>();
    let out = out.into_iter().map(|n| (n, portsc(v, n).unwrap())).collect();
    v.reported();
    out
}

#[test]
fn a_hub_pulled_takes_its_hid_children_along_whoever_lists_first() {
    let mut h = Fake::default();
    let low = || Device { speed: SPEED_LOW, kind: Kind::Bind };
    let hub = HubModel::new(false, 4).plug(1, low()).plug(2, low());
    let mut hubs = vec![root_hub(&mut h, hub, ROOT, SPEED_HIGH)];
    walk(&mut h, &mut hubs, &mut Parker);
    walk(&mut h, &mut hubs, &mut Parker);
    let mut v = Virt::default();
    let ports: Vec<(u8, u8)> = h
        .parked
        .iter()
        .map(|(s, place, mps0)| {
            let p = parse_park(&park_body(*s, place, *mps0)).expect("a body the host takes");
            (*s, v.park(p).expect("a virtual port"))
        })
        .collect();
    let [(kbd, kbd_port), (mouse, mouse_port)] = ports[..] else { panic!("parked {ports:?}") };
    assert_eq!(v.claim(kbd_port, HID_SLOT).map(|p| p.slot), Some(kbd), "the keyboard claimed");
    let _ = listing(&mut v);

    let mut tried = [0u8; 256];
    roots(&mut h, &[(ROOT, 0, 0)], &mut hubs, &mut tried);
    assert!(hubs.is_empty(), "the hub is forgotten");
    let mut said = Vec::new();
    for &s in &h.disabled {
        said.push((s, v.disable(s)));
    }
    assert!(said.contains(&(mouse, Disable::Detach(mouse))), "the mouse goes at once: {said:?}");
    assert!(said.contains(&(kbd, Disable::Detached)), "the keyboard waits for its claimant");
    assert!(v.at(mouse_port).is_none());

    // Another caller lists the ports first; the HID driver lists after.
    let first = listing(&mut v);
    assert_eq!(first.len(), 1);
    let (n, sc) = first[0];
    assert_eq!(n, kbd_port);
    assert_eq!(sc & (CONNECTED | CONNECT_CHANGE), CONNECT_CHANGE, "gone, and changed");
    for _ in 0..3 {
        let later = listing(&mut v);
        assert_eq!(later.len(), 1, "the port stays listed until its claimant lets go");
        assert_eq!(later[0].1 & CONNECTED, 0, "a later listing reads it connected");
    }

    assert_eq!(v.disable(HID_SLOT), Disable::ReleaseGone(kbd), "both slots go");
    assert!(listing(&mut v).is_empty(), "and the port with them");
}

#[test]
fn the_hid_driver_forgets_a_port_by_the_bit_the_host_clears() {
    let consts =
        include_str!("../../capsule_driver_usb_hid/src/orchestrator/enumerate/constants.rs");
    assert!(consts.contains("pub(super) const PORTSC_CONNECTED: u32 = 1;"));
    assert_eq!(CONNECTED, 1);
    let run = include_str!("../../capsule_driver_usb_hid/src/orchestrator/enumerate/run.rs");
    let at = run.find("if snap.portsc_raw & PORTSC_CONNECTED == 0 {").expect("the test");
    assert!(run[at..].trim_start_matches(|c| c != '\n').trim_start().starts_with("forget("));
}
