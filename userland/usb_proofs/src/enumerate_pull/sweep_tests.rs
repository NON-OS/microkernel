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

//! Two thousand passes over a port a device is plugged into, pulled from at
//! a random step of its enumeration or left in, beside a keyboard bound on
//! another port that stays: after every pass the controller holds exactly
//! the slots something is bound on, no slot is given back twice, nothing is
//! bound on a port that read empty, and the keyboard that stays is never
//! touched. At the end a clean plug binds.

use super::classify::CALLS;
use super::devices::Devices;
use super::root_ports::RootPorts;
use super::run::enumerate;
use crate::rng::Rng;
use crate::xhci::plug::{arm, set_port, with};
use nonos_libc::{advance_ms, reset};

const XHCI: u32 = 7;
const STAYS: u8 = 2;
const CHURN: u8 = 5;
const STEPS: usize = 2 + CALLS;

fn plug(port: u8, pull_at: Option<usize>) {
    set_port(port, true);
    with(|p| (p.at, p.steps, p.pull_at) = (port, 0, pull_at));
}

fn holds_only_what_is_bound(devs: &Devices, pass: usize) {
    let mut bound: Vec<u8> = devs.eps.iter().map(|e| e.slot).collect();
    let mut live = with(|p| p.live.clone());
    bound.sort_unstable();
    bound.dedup();
    live.sort_unstable();
    assert_eq!(live, bound, "pass {pass}: the slots kept are the slots bound");
    assert!(with(|p| p.strays.is_empty()), "pass {pass}: a slot given back twice");
}

#[test]
fn random_pulls_leave_no_slot_behind_and_never_touch_the_device_that_stays() {
    reset();
    arm(&[STAYS, CHURN]);
    set_port(CHURN, false);
    plug(STAYS, None);
    let (mut roots, mut devs) = (RootPorts::new(), Devices::new());
    enumerate(XHCI, &mut roots, &mut devs);
    let kept = devs.eps[0].slot;
    let mut rng = Rng::seeded(0x5eed_0b1e);
    for pass in 0..2000 {
        match rng.below(4) {
            0 => plug(CHURN, Some(1 + rng.below(STEPS))),
            1 => plug(CHURN, None),
            2 => set_port(CHURN, false),
            _ => {}
        }
        let plugged = with(|p| p.ports.contains(&(CHURN, true)));
        advance_ms(rng.below(30_000) as i64);
        enumerate(XHCI, &mut roots, &mut devs);
        holds_only_what_is_bound(&devs, pass);
        assert!(devs.eps.iter().any(|e| e.root_port == STAYS && e.slot == kept), "pass {pass}");
        if !plugged {
            assert!(
                devs.eps.iter().all(|e| e.root_port != CHURN),
                "pass {pass}: bound while empty"
            );
        }
    }
    set_port(CHURN, false);
    enumerate(XHCI, &mut roots, &mut devs);
    plug(CHURN, None);
    advance_ms(60_000);
    enumerate(XHCI, &mut roots, &mut devs);
    assert_eq!(devs.eps.iter().filter(|e| e.root_port == CHURN).count(), 1);
    holds_only_what_is_bound(&devs, 2000);
}
