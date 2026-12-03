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
//! The lab card's rules for every input: net.raw reaches a card exactly when
//! it is the lab card, the stack never does, and no function is ever both
//! the lab driver's and the uplink driver's.

use super::held::cards::callers;
use super::nics::Link;
use super::scope_pin::pinned;

fn any_link() -> Link {
    match kani::any::<u8>() % 3 {
        0 => Link::Wired,
        1 => Link::Wifi,
        _ => Link::Lab,
    }
}

#[kani::proof]
#[kani::unwind(20)]
fn net_raw_reaches_a_card_exactly_when_it_is_the_lab_card() {
    let link = any_link();
    assert_eq!(callers(link).contains(&"net.raw"), link == Link::Lab);
}

#[kani::proof]
fn the_stack_never_reaches_the_lab_card() {
    let lab = callers(Link::Lab);
    assert!(!lab.contains(&"net.core") && !lab.contains(&"net.l2"));
    assert_eq!(lab, &["net.raw"]);
}

#[kani::proof]
fn no_function_is_both_drivers() {
    let lab = (kani::any(), kani::any(), kani::any(), kani::any());
    let at =
        if kani::any() { Some((kani::any(), kani::any(), kani::any(), kani::any())) } else { None };
    let pins = [("driver.virtio_net0", lab, false), ("driver.virtio_net1", lab, true)];
    let uplink = pinned(&pins, "driver.virtio_net0", at);
    let lab_driver = pinned(&pins, "driver.virtio_net1", at);
    assert!(!(uplink && lab_driver));
    // The lab driver's only function is the one at the lab location.
    assert_eq!(lab_driver, at == Some(lab));
    // A function whose location is not known is neither's.
    if at.is_none() {
        assert!(!uplink && !lab_driver);
    }
}
