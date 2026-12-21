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

//! SynSent `step`: a SYN-ACK acking the SYN sets the peer sequence, window,
//! scale and MSS, moves to Established and replies with an ACK; an ACK of
//! anything else is answered with a reset at it.

use alloc::vec::Vec;

use crate::server::tcp_rx::action::RxAction;
use crate::state::Entry;
use crate::tcp::{State, TcpHeader, FLAG_ACK, FLAG_SYN};

pub fn step(e: &mut Entry, hdr: &TcpHeader) -> RxAction {
    if hdr.flags & (FLAG_SYN | FLAG_ACK) == FLAG_SYN | FLAG_ACK && hdr.ack == e.tcb.send.nxt {
        e.tcb.recv.nxt = hdr.seq.wrapping_add(1);
        e.tcb.send.una = hdr.ack;
        // The the window of SYN-ACK is never scaled (RFC 7323 2.2).
        e.tcb.send.agree_scale(crate::tcp::syn_profile::NORMALISED, hdr.wscale);
        e.tcb.send.wnd = u32::from(hdr.window);
        e.tcb.send.mss = crate::tcp::send_mss(hdr.mss);
        e.tcb.send.wl1 = hdr.seq;
        e.tcb.send.wl2 = hdr.ack;
        e.tcb.state = State::Established;
        return RxAction::Reply(e.tcb, FLAG_ACK, Vec::new());
    }
    // An ACK of anything but our SYN is answered with a reset at it and
    // dropped, and the connect waits on for the true answer (RFC 9293,
    // SYN-SENT). A reset never gets here, so none is answered.
    if hdr.has_flag(FLAG_ACK) && hdr.ack != e.tcb.send.nxt {
        return RxAction::Rst { local: e.tcb.local, remote: e.tcb.remote, seq: hdr.ack, ack: 0 };
    }
    RxAction::None
}
