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

//! A UDP port net.core holds bound answers one client: a second binder,
//! the same client included, is refused until the first unbinds or ends
//! (NKA-2026-127).

use crate::core_tables::ports::Ports;

type Binds = Ports<u32, 16>;
const A: u32 = 40;
const B: u32 = 41;
const NTP: u16 = 50123;

#[test]
fn a_held_port_is_refused_to_every_other_binder_until_it_is_let_go() {
    let mut t = Binds::new();
    assert!(t.insert(A, NTP, 7));
    assert!(t.holds(NTP) && !t.holds(NTP + 1));
    assert!(!t.insert(B, NTP, 8), "B bound the port A holds");
    assert!(!t.insert(A, NTP, 9), "A bound its own port twice");
    assert_eq!(t.get(A, NTP), Some(7));
    t.remove(A, NTP);
    assert!(t.insert(B, NTP, 8), "a port let go binds again");
    assert_eq!(t.take_ended(|pid| pid != B), vec![8]);
    assert!(t.insert(A, NTP, 7), "an ended holder's port binds again");
}

/// Every sequence of four binds and unbinds over two clients and two
/// ports, against a model where a port has at most one holder.
#[test]
fn no_sequence_leaves_a_port_with_two_holders() {
    let mut steps: Vec<(bool, u32, u16)> = Vec::new();
    for bind in [true, false] {
        for owner in [A, B] {
            steps.extend([1u16, 2].map(|port| (bind, owner, port)));
        }
    }
    for n in 0..steps.len().pow(4) {
        let (mut t, mut model): (Binds, Vec<(u32, u16)>) = (Binds::new(), Vec::new());
        let mut k = n;
        for _ in 0..4 {
            let (bind, owner, port) = steps[k % steps.len()];
            k /= steps.len();
            if bind {
                let free = !model.iter().any(|(_, p)| *p == port);
                assert_eq!(t.insert(owner, port, 1), free, "{n}");
                if free {
                    model.push((owner, port));
                }
            } else {
                t.remove(owner, port);
                model.retain(|e| *e != (owner, port));
            }
            for port in [1u16, 2] {
                let holders = [A, B].iter().filter(|o| t.get(**o, port).is_some()).count();
                assert!(holders <= 1, "{n}");
                assert_eq!(t.holds(port), model.iter().any(|(_, p)| *p == port), "{n}");
            }
        }
    }
}

#[test]
fn the_bind_handler_refuses_a_held_port_after_reaping_ended_holders() {
    let ports = include_str!("../../capsule_net_core/src/udp_ports.rs");
    let at = |s: &str| ports.find(s).unwrap_or(usize::MAX);
    assert!(at("table.holds(local_port)") < at("table.insert(owner_pid"));
    let bind = include_str!("../../capsule_net_core/src/server/handlers/udp/bind.rs");
    assert!(bind.contains("BindOutcome::TableFull | BindOutcome::InUse => {"));
    assert!(bind.contains("BindOutcome::InUse => E_PORT_IN_USE"));
}
