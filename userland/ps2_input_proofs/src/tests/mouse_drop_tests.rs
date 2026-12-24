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

//! PS/2 mouse input is never dropped unsaid: a packet the kernel's input
//! queue refuses, or the driver's own packet queue has no room for, is
//! counted, the run of them said when it begins and, once SETTLE packets in
//! a row have gone through, said with how many were lost.

use nonos_libc::{refuse_posts, take_debug, take_events, INPUT_KIND_POINTER_REL};

use super::controller::{Keyboard, MouseKind};
use super::serving::{deliver, serving};
use super::shared::Handle;
use crate::mouse::drop_run::SETTLE;
use crate::mouse::event::MouseEvent;
use crate::mouse::ring::MOUSE_RING_CAPACITY;
use crate::server::context::Context;
use crate::server::pump::pump;

/// One packet: no buttons, the sync bit, then dx 2 and dy 1.
const MOVE: [(u8, bool); 3] = [(0x08, true), (2, true), (1, true)];

fn moves(n: usize) -> Vec<(u8, bool)> {
    MOVE.iter().copied().cycle().take(3 * n).collect()
}

/// Hand the controller `bytes` and run the pump until it has drained them.
fn deliver_all(ctl: &Handle, ctx: &mut Context, bytes: &[(u8, bool)]) {
    deliver(ctl, ctx, bytes);
    while !ctl.borrow().output.is_empty() {
        pump(ctx, &mut 0);
    }
}

fn pointer_moves() -> usize {
    take_events().iter().filter(|e| e.kind == INPUT_KIND_POINTER_REL).count()
}

#[test]
fn moves_the_input_queue_refuses_are_counted_and_said() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Present { wheel: false });
    let _ = (take_debug(), take_events());
    refuse_posts(4);
    deliver_all(&ctl, &mut ctx, &moves(4));
    assert_eq!(pointer_moves(), 0, "nothing went through");
    assert_eq!(ctx.mouse_drops.total, 4);
    let said = take_debug();
    assert_eq!(said.len(), 1, "one line for the run: {said:?}");
    assert!(said[0].contains("mouse input is being dropped"), "{said:?}");

    deliver_all(&ctl, &mut ctx, &moves(SETTLE as usize));
    assert_eq!(pointer_moves() as u64, SETTLE);
    let said = take_debug();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("mouse input gets through again"), "{said:?}");
    assert!(said[0].contains("4 events were dropped (4 since start)"), "{said:?}");
}

#[test]
fn packets_the_driver_queue_has_no_room_for_are_counted_and_said() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Present { wheel: false });
    let _ = (take_debug(), take_events());
    // More packets than the queue holds, parsed before the pump runs.
    let ev = MouseEvent { dx: 2, dy: 1, dz: 0, buttons: 0, flags: 0 };
    let sent = MOUSE_RING_CAPACITY + 70;
    (0..sent).for_each(|_| ctx.mouse_ring.push(ev));
    let lost = ctx.mouse_ring.events_dropped;
    assert!(lost > 0, "the queue filled");
    deliver_all(&ctl, &mut ctx, &[]);
    assert_eq!(ctx.mouse_drops.total, lost);
    assert_eq!(pointer_moves() as u64, sent as u64 - lost);
    let said = take_debug();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("mouse input is being dropped"), "{said:?}");
    let want = format!("{lost} events were dropped ({lost} since start)");
    assert!(said[1].contains(&want), "{said:?}");
    // Counted once: the next pass finds nothing new in the queue's count.
    pump(&mut ctx, &mut 0);
    assert_eq!(ctx.mouse_drops.total, lost);
    assert!(take_debug().is_empty());
}

#[test]
fn a_mouse_with_room_says_nothing_about_drops() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Present { wheel: false });
    let _ = (take_debug(), take_events());
    for _ in 0..20 {
        deliver_all(&ctl, &mut ctx, &moves(50));
    }
    assert_eq!(pointer_moves(), 1000);
    assert_eq!(ctx.mouse_drops.total, 0);
    assert!(take_debug().iter().all(|l| !l.contains("dropped")));
}
