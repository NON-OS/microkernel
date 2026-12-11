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

//! The VMBus core can no longer reach a channel a driver holds: UNLOAD and
//! INITIATE_CONTACT wait until no channel is bound, and RELID_RELEASED may
//! not name a bound relid (NKA-2026-082).

use super::channels::Channels;
use super::tests_vmbus::{msg, put32, world, RELID};
use super::vmbus_out::reaches_bound;

fn asks(c: &Channels, m: &[u8]) -> bool {
    reaches_bound(m, c.any_bound(), |relid| c.bound(relid))
}

fn released(relid: u32) -> Vec<u8> {
    let mut m = msg(13, 12);
    put32(&mut m, 8, relid);
    m
}

#[test]
fn a_bound_channel_stops_the_bus_wide_messages_and_its_own_release() {
    let (bound, free) = (world(), Channels::new());
    assert!(bound.any_bound() && !free.any_bound());
    for kind in [16u32, 14] {
        assert!(asks(&bound, &msg(kind, 40)), "kind {kind} with a channel bound");
        assert!(!asks(&free, &msg(kind, 40)), "kind {kind} with none");
    }
    assert!(asks(&bound, &released(RELID)));
    assert!(!asks(&bound, &released(RELID + 1)));
    assert!(!asks(&free, &released(RELID)));
    assert!(asks(&bound, &msg(13, 8)), "a release too short to name its relid");
    assert!(!asks(&bound, &msg(3, 8)), "the request for offers reaches no channel");
}

#[test]
fn the_core_post_asks_under_the_table_lock_before_it_posts() {
    let src = include_str!("../../../../src/arch/x86_64/hypervisor/hv/synic.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    let lock = at("let mut channels = CHANNELS.lock();\n    if reaches_bound(");
    assert!(lock < at("sent(post(connection, ty, payload))?;"));
    let sent = at("sent(post(connection, ty, payload))?;");
    assert!(sent < at("channels.take_core_message(connection, payload);"));
}
