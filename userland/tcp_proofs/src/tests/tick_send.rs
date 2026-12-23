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

//! How long net.tcp waits for input and how much it sends at once. With
//! nothing held it waits on its inbox alone; otherwise until the next
//! deadline, held to 10..250 ms, or 250 ms when none is set. A send takes
//! no more than the usable window, and a peer that announced no MSS is
//! sent ours.

use crate::peer::{fresh, sent, LOCAL, REMOTE};
use crate::server::sender::drain_send;
use crate::server::tick::recv_budget;
use crate::state::{TimerKind, TABLE};
use crate::tcp::{Endpoint4, State, Tcb, MSS};

fn add() -> u32 {
    let mut tcb = Tcb::listen(Endpoint4 { ip: LOCAL, port: 80 });
    tcb.state = State::Established;
    tcb.remote = Endpoint4 { ip: REMOTE, port: 40000 };
    TABLE.lock().insert(1, 0, tcb).ok().expect("room")
}

#[test]
fn the_wait_runs_to_the_next_deadline_within_its_bounds() {
    let _g = fresh();
    assert_eq!(recv_budget(), 0, "nothing held");
    let h = add();
    assert_eq!(recv_budget(), 250, "no deadline set");
    let now = 1_000_000;
    TABLE.lock().timers.arm(h, TimerKind::FinWait2, now + 3);
    assert_eq!(recv_budget(), 10);
    TABLE.lock().timers.arm(h, TimerKind::FinWait2, now + 100);
    assert_eq!(recv_budget(), 100);
    TABLE.lock().timers.arm(h, TimerKind::FinWait2, now + 10_000);
    assert_eq!(recv_budget(), 250);
}

#[test]
fn a_send_takes_the_usable_window_and_our_mss_by_default() {
    let _g = fresh();
    let h = add();
    let _ = sent();
    let sizes = |wnd: u32| {
        let mut t = TABLE.lock();
        let e = t.by_handle_mut(h).expect("held");
        e.tcb.send.wnd = wnd;
        e.tcb.send.una = e.tcb.send.nxt;
        e.retx = crate::state::RetxQueue::new();
        e.snd_buf.extend(vec![1u8; 2 * MSS]);
        drain_send(e);
        e.snd_buf.clear();
        drop(t);
        sent().iter().map(|s| s.payload.len()).collect::<Vec<_>>()
    };
    assert_eq!(sizes(100), vec![100], "the window");
    assert_eq!(sizes(1 << 20)[0], MSS, "no MSS announced: ours");
}
