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

//! A keyboard whose reads driver.xhci0 stopped answering is taken up
//! afresh: its slot is given back, its port forgotten, and the next pass
//! binds it again from the start, on a slot enabled anew.

use super::constants::TRIES;
use super::devices::Devices;
use super::forget::take_afresh;
use super::root_ports::RootPorts;
use super::run::enumerate;
use crate::xhci::plug::{arm, set_port, with};
use nonos_libc::reset;

const XHCI: u32 = 7;
const PORT: u8 = 4;

#[test]
fn a_keyboard_with_no_answer_is_bound_afresh_on_the_next_pass() {
    reset();
    arm(&[PORT]);
    set_port(PORT, true);
    with(|p| (p.at, p.steps, p.pull_at) = (PORT, 0, None));
    let (mut roots, mut devs) = (RootPorts::new(), Devices::new());
    enumerate(XHCI, &mut roots, &mut devs);
    assert_eq!((devs.eps.len(), roots.tries[PORT as usize]), (1, TRIES), "bound");
    let first = devs.eps[0].slot;

    take_afresh(XHCI, PORT, &mut roots, &mut devs);
    assert!(devs.eps.is_empty(), "its endpoints dropped");
    assert_eq!(roots.tries[PORT as usize], 0, "its port tried from none");
    assert_eq!(with(|p| p.given_back.clone()), vec![first], "its slot given back");

    with(|p| p.steps = 0);
    enumerate(XHCI, &mut roots, &mut devs);
    assert_eq!(devs.eps.len(), 1, "the keyboard is back");
    assert_eq!(with(|p| p.live.clone()), vec![devs.eps[0].slot], "on a slot enabled anew");
}
