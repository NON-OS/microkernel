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

//! net.core listener table and gate as they ship, under any opens, closes,
//! queued connections, takes, restores, drops and ended owners, checked after
//! each step against a plain model of every slot and the network choice.

#![no_main]

extern crate alloc;
use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_net_core/src/listeners/gate.rs"]
mod gate;
// The development destinations the gate lets through on any route.
#[path = "../../../capsule_net_core/src/listeners/lane_exempt.rs"]
mod lane_exempt;
// The network choice of the person, mapped once, as the gate names it.
#[path = "net_listen_gate.rs"]
mod gate_check;
#[path = "../../../route_choice/src/choice.rs"]
mod route_choice;
#[path = "../../../capsule_net_core/src/listeners/table.rs"]
mod table;
// The plain model and its check, and one step on both.
#[path = "net_listen_model.rs"]
mod model;
#[path = "net_listen_step.rs"]
mod step;
use gate_check::gate_holds;
use model::{check, Model, B, N};
use table::Listeners;

fuzz_target!(|data: &[u8]| {
    let mut t = Listeners::<u16, N, B>::new();
    let mut m: Model = Default::default();
    let mut next: u16 = 1;
    for op in data.chunks_exact(3) {
        gate_holds(op);
        step::step(&mut t, &mut m, op, &mut next);
        check(&mut t, &m, |h| (h ^ u16::from(op[0])) % 2 == 0);
    }
    if data.len() % 2 == 1 {
        t.forget_all();
        assert!(!t.any());
        return;
    }
    let mut all = t.take_all();
    let mut want: Vec<u16> =
        m.iter().flatten().flat_map(|e| core::iter::once(e.2).chain(e.3.iter().copied())).collect();
    all.sort_unstable();
    want.sort_unstable();
    assert_eq!(all, want);
    assert!(!t.any());
});
