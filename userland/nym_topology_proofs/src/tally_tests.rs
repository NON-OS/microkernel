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

//! What arrives once a packet is counted, not said: our own cover coming back
//! was tens of thousands of lines a boot. The counts are said once a minute,
//! only when one changed, and with nothing of any message in them.

#[path = "../../capsule_net_nym/src/trace/tally.rs"]
mod tally;

use tally::{count, first_own_loop, take, worth_saying, Kind, KINDS};

const ROUTE_REPLY: &str = include_str!("../../capsule_net_nym/src/server/handlers/route_reply.rs");
const RECV_ACCEPT: &str = include_str!("../../capsule_net_nym/src/server/handlers/recv_accept.rs");
const SHARED: &str = include_str!("../../capsule_net_nym/src/server/outbound/shared.rs");

#[test]
fn counts_are_said_only_when_one_changed_and_start_again() {
    let _ = take();
    assert!(!worth_saying(&take()), "a quiet minute says nothing");
    for _ in 0..1373 {
        count(Kind::OwnLoopBack);
    }
    count(Kind::Pushed);
    let counts = take();
    assert_eq!(counts.len(), KINDS);
    assert_eq!(counts[Kind::OwnLoopBack as usize], 1373);
    assert_eq!(counts[Kind::Pushed as usize], 1);
    assert!(worth_saying(&counts));
    assert!(!worth_saying(&take()), "from zero again");
    let all = [
        Kind::GatewaySend,
        Kind::FrameIn,
        Kind::Pushed,
        Kind::AckAgain,
        Kind::OwnLoopBack,
        Kind::Unopened,
        Kind::Unheard,
    ];
    for kind in all {
        count(kind);
    }
    assert_eq!(take(), [1; KINDS], "each kind its own count, in the order said");
}

#[test]
fn our_own_loop_cover_is_said_once() {
    assert!(first_own_loop(), "the first is said");
    assert!(!first_own_loop(), "never twice");
}

#[test]
fn no_line_a_packet_and_no_size_in_the_counts() {
    for text in [ROUTE_REPLY, RECV_ACCEPT] {
        assert!(!text.contains("say_num(b\"pushed message bytes\""));
        assert!(!text.contains("say_num(b\"gateway frame bytes\""));
        assert!(!text.contains("no reply block key matched"));
    }
    assert!(ROUTE_REPLY.contains("if keys_held() != 0 {"));
    assert!(SHARED.contains("if trace::tally::worth_saying(&counts) {"));
}
