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

//! A hub pulled off its root port with a hub and two mice below it: the
//! walk forgets all four, gives every slot back once, and says in one line
//! that the hub went and how many slots went with it. An empty root port
//! with no hub on it says nothing.

use nonos_usb_hub::{roots, SPEED_HIGH, SPEED_LOW};

use crate::fake::{root_hub, walk, Bind, Device, Fake, HubModel, Kind};

const ROOT: u8 = 3;

#[test]
fn a_hub_pulled_with_a_hub_and_two_mice_below_gives_back_all_four_and_says_so() {
    let mut h = Fake::default();
    let mouse = || Device { speed: SPEED_LOW, kind: Kind::Bind };
    let inner = HubModel::new(false, 4).plug(2, mouse()).plug(3, mouse());
    let outer =
        HubModel::new(false, 4).plug(1, Device { speed: SPEED_HIGH, kind: Kind::Hub(inner) });
    let mut hubs = vec![root_hub(&mut h, outer, ROOT, SPEED_HIGH)];
    let mut c = Bind::default();
    walk(&mut h, &mut hubs, &mut c);
    walk(&mut h, &mut hubs, &mut c);
    assert_eq!(hubs.len(), 2, "both hubs held");
    let mut held: Vec<u8> =
        hubs.iter().flat_map(|x| core::iter::once(x.slot).chain(x.child)).collect();
    held.retain(|&s| s != 0);
    held.sort();
    held.dedup();
    assert_eq!(held.len(), 4, "two hubs and two mice: {held:?}");
    let mut tried = [0u8; 256];
    roots(&mut h, &[(ROOT, 0, 0)], &mut hubs, &mut tried);
    assert!(hubs.is_empty(), "nothing below the root port is held");
    let mut gone = h.disabled.clone();
    gone.sort();
    assert_eq!(gone, held, "every slot held, given back once");
    let line =
        format!("[usb-hub] root port {ROOT}: hub unplugged; it and the devices below it give back");
    let said: Vec<_> = h.lines.iter().filter(|l| l.starts_with(&line)).collect();
    assert_eq!(said.len(), 1, "{:?}", h.lines);
    assert!(said[0].contains(&format!("give back {} slot(s)", gone.len())), "{}", said[0]);
}

#[test]
fn an_empty_root_port_with_no_hub_says_nothing() {
    let mut h = Fake::default();
    let mut hubs = Vec::new();
    let mut tried = [0u8; 256];
    roots(&mut h, &[(ROOT, 0, 0)], &mut hubs, &mut tried);
    assert!(h.lines.iter().all(|l| !l.contains("hub unplugged")), "{:?}", h.lines);
    assert!(h.disabled.is_empty());
}
