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

//! net.tcp's periodic scans on entries set up by hand. A retransmission
//! resends, counts, restarts its timer, drops the window to a segment and
//! backs the timeout off, and the connection ends one past MAX_RETX with
//! its timers. The persist timer runs only for a sender stalled on a closed
//! window, CLOSE-WAIT included. Orphans are looked for at most every 2 s,
//! and room is announced only while this end still receives.

use crate::peer::{fresh, sent, LOCAL, REMOTE};
use crate::server::{orphans, persist, retransmit, room};
use crate::state::{RetxSeg, TimerKind, TABLE};
use crate::tcp::persist::Persist;
use crate::tcp::{Endpoint4, State, Tcb, MAX_RETX, MSS, RTO_INIT_MS};

fn add(owner: u32, state: State) -> u32 {
    let mut tcb = Tcb::listen(Endpoint4 { ip: LOCAL, port: 80 });
    tcb.state = state;
    tcb.remote = Endpoint4 { ip: REMOTE, port: 40000 };
    TABLE.lock().insert(owner, 0, tcb).ok().expect("room")
}

fn with<R>(h: u32, f: impl FnOnce(&mut crate::state::Entry) -> R) -> Option<R> {
    TABLE.lock().by_handle_mut(h).map(f)
}

#[test]
fn a_retransmission_counts_restarts_and_backs_off() {
    let _g = fresh();
    let h = add(1, State::Established);
    let seg = RetxSeg { seq: 100, flags: 0, data: b"abc".to_vec(), sent_ms: 0, xmits: 1 };
    with(h, |e| e.retx.push(seg));
    retransmit::scan(u64::from(RTO_INIT_MS));
    let after = with(h, |e| {
        let xmits = e.retx.oldest_mut().map(|s| s.xmits);
        (xmits, e.cc.cwnd(), e.rtt.rto_ms(), e.retx.due(2999, 2000), e.retx.due(3000, 2000))
    });
    assert_eq!(after, Some((Some(2), MSS as u32, 2 * RTO_INIT_MS, false, true)));
}

#[test]
fn a_connection_ends_one_past_max_retx_with_its_timers() {
    let _g = fresh();
    let h = add(1, State::Established);
    let seg = RetxSeg { seq: 1, flags: 0, data: b"x".to_vec(), sent_ms: 0, xmits: MAX_RETX };
    with(h, |e| e.retx.push(seg));
    TABLE.lock().timers.arm(h, TimerKind::FinWait2, 1 << 40);
    retransmit::scan(u64::from(RTO_INIT_MS));
    assert!(with(h, |_| ()).is_none(), "ended");
    assert_eq!(TABLE.lock().timers.deadline_of(h, TimerKind::FinWait2), None);
}

#[test]
fn the_persist_timer_runs_only_for_a_stalled_sender() {
    let _g = fresh();
    let stall = |e: &mut crate::state::Entry| {
        e.tcb.send.wnd = 0;
        e.snd_buf.extend(b"queued");
    };
    let close_wait = add(1, State::CloseWait);
    let listen = add(1, State::Listen);
    let open = add(1, State::Established);
    with(close_wait, stall);
    with(listen, stall);
    with(open, |e| e.persist = Persist { due_ms: 5, wait_ms: 5, unanswered: 0 });
    persist::scan(10);
    assert_ne!(with(close_wait, |e| e.persist), Some(Persist::IDLE), "CLOSE-WAIT still sends");
    assert_eq!(with(listen, |e| e.persist), Some(Persist::IDLE), "a listener sends nothing");
    assert_eq!(with(open, |e| e.persist), Some(Persist::IDLE), "an open window");
}

#[test]
fn orphans_are_looked_for_at_most_every_two_seconds() {
    let _g = fresh();
    let base = u64::MAX / 2;
    orphans::reap_if_due(base);
    let h = add(77, State::Established);
    nonos_libc::end_pid(77);
    orphans::reap_if_due(base + 1);
    assert!(with(h, |_| ()).is_some(), "too soon");
    orphans::reap_if_due(base + 2_000);
    assert!(with(h, |_| ()).is_none(), "two seconds on");
}

#[test]
fn room_is_announced_only_while_this_end_receives() {
    let _g = fresh();
    let h = add(1, State::CloseWait);
    let _ = sent();
    with(h, room::announce);
    assert!(sent().is_empty(), "the peer has finished sending");
    let h = add(1, State::Established);
    with(h, room::announce);
    assert_eq!(sent().len(), 1);
}
