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

//! A keyboard pulled out at each controller call of its enumeration: the
//! slot enabled for it is given back exactly once, nothing stays bound, the
//! next pass sees the port empty and forgets it, and the keyboard plugged
//! back in binds and is let go of when it leaves.

use super::classify::CALLS;
use super::constants::TRIES;
use super::devices::Devices;
use super::root_ports::RootPorts;
use super::run::enumerate;
use crate::xhci::plug::{arm, set_port, with};
use nonos_libc::reset;

const XHCI: u32 = 7;
const PORT: u8 = 4;
/// Enable the slot, address the device, then classify's calls.
const STEPS: usize = 2 + CALLS;

fn pass(roots: &mut RootPorts, devs: &mut Devices) {
    enumerate(XHCI, roots, devs);
    assert!(with(|p| p.strays.is_empty()), "a slot given back that was not enabled");
}

fn plug(pull_at: Option<usize>) {
    set_port(PORT, true);
    with(|p| (p.at, p.steps, p.pull_at) = (PORT, 0, pull_at));
}

#[test]
fn a_keyboard_pulled_at_each_step_gives_back_its_slot_once_and_binds_when_back() {
    for k in 1..=STEPS {
        reset();
        arm(&[PORT]);
        plug(Some(k));
        let (mut roots, mut devs) = (RootPorts::new(), Devices::new());
        pass(&mut roots, &mut devs);
        let enabled = usize::from(k > 1);
        assert!(devs.eps.is_empty(), "pulled at {k}: nothing is bound");
        assert!(with(|p| p.live.is_empty()), "pulled at {k}: no slot kept");
        assert_eq!(with(|p| p.given_back.len()), enabled, "pulled at {k}");
        assert_eq!(roots.tries[PORT as usize], 1, "pulled at {k}: one try spent");

        pass(&mut roots, &mut devs);
        assert_eq!(roots.tries[PORT as usize], 0, "pulled at {k}: the empty port is forgotten");
        assert_eq!(
            with(|p| p.given_back.len()),
            enabled,
            "pulled at {k}: nothing given back twice"
        );

        plug(None);
        pass(&mut roots, &mut devs);
        assert_eq!(devs.eps.len(), 1, "pulled at {k}: the keyboard binds when back");
        let slot = devs.eps[0].slot;
        assert_eq!(with(|p| p.live.clone()), vec![slot], "pulled at {k}");
        assert_eq!(roots.tries[PORT as usize], TRIES);
        pass(&mut roots, &mut devs);
        assert_eq!(with(|p| p.steps), STEPS, "pulled at {k}: a bound port is not set up twice");

        set_port(PORT, false);
        pass(&mut roots, &mut devs);
        assert!(devs.eps.is_empty() && with(|p| p.live.is_empty()), "pulled at {k}");
        assert_eq!(with(|p| p.given_back.last().copied()), Some(slot), "pulled at {k}");
    }
}

#[test]
fn a_port_that_failed_three_times_waits_for_the_device_to_leave() {
    reset();
    arm(&[PORT]);
    let (mut roots, mut devs) = (RootPorts::new(), Devices::new());
    for _ in 0..TRIES {
        plug(Some(2));
        pass(&mut roots, &mut devs);
        assert!(with(|p| p.live.is_empty()));
    }
    assert_eq!(roots.tries[PORT as usize], TRIES);
    plug(None);
    nonos_libc::advance_ms(120_000);
    pass(&mut roots, &mut devs);
    assert_eq!(with(|p| p.steps), 0, "the port is left alone while the device stays in");
    assert!(devs.eps.is_empty());

    set_port(PORT, false);
    pass(&mut roots, &mut devs);
    assert_eq!(roots.tries[PORT as usize], 0);
    plug(None);
    pass(&mut roots, &mut devs);
    assert_eq!(devs.eps.len(), 1, "plugged back in, it binds");
}

#[test]
fn a_busy_port_keeps_no_slot_and_spends_no_try() {
    reset();
    arm(&[PORT]);
    plug(None);
    with(|p| p.busy = true);
    let (mut roots, mut devs) = (RootPorts::new(), Devices::new());
    pass(&mut roots, &mut devs);
    assert!(devs.eps.is_empty() && with(|p| p.live.is_empty()));
    assert_eq!(with(|p| p.given_back.len()), 1);
    assert_eq!(roots.tries[PORT as usize], 0);
}
