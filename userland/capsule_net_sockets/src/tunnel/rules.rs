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
//! What a tunnelled stream shows its caller, from what it holds: the rules
//! for its queues and its readiness, kept apart from the proxy calls so the
//! host proofs hold them. The bytes of a tunnel reach this service only when it
//! asks the proxy, so the service keeps what has come (inbound) and what is
//! still to go (outbound), and a caller reads and writes those.

/// The most bytes held for the caller to read. The pump stops asking the
/// proxy for more until the caller has read some.
pub const IN_MAX: usize = 256 * 1024;

/// The most bytes held to be carried out. A send that would pass it is
/// refused as no room, and the caller tries again once the queue drains.
pub const OUT_MAX: usize = 64 * 1024;

/// Readable: bytes are held, or the stream has ended (a read says so).
pub const READABLE: u8 = 0x01;
/// Writable: the tunnel is open and has room for more.
pub const WRITABLE: u8 = 0x02;
/// Finished: the far end ended the stream and every byte has been read.
pub const FINISHED: u8 = 0x04;

/// Where a tunnel is in its life.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// The proxy is still opening it: nothing reads or writes yet.
    Opening,
    Open,
    /// The far end finished: what is held is the last of it.
    Ended,
    /// The proxy failed or lost it: nothing more comes or goes.
    Broken,
}

/// Whether a send of `len` bytes fits behind `held` bytes still to go. A
/// send is taken whole or not at all, as the send of a stream always is here; an
/// empty queue takes any send, so none waits for room that cannot come.
pub fn send_fits(phase: Phase, held: usize, len: usize) -> bool {
    phase == Phase::Open && (held == 0 || held.saturating_add(len) <= OUT_MAX)
}

/// The readiness bits of a tunnel in `phase` holding `inbound` bytes to read
/// and `outbound` bytes still to go.
pub fn level(phase: Phase, inbound: usize, outbound: usize) -> u8 {
    let mut bits = 0;
    if inbound > 0 || matches!(phase, Phase::Ended | Phase::Broken) {
        bits |= READABLE;
    }
    if phase == Phase::Open && outbound < OUT_MAX {
        bits |= WRITABLE;
    }
    if inbound == 0 && matches!(phase, Phase::Ended | Phase::Broken) {
        bits |= FINISHED;
    }
    bits
}

/// What a read comes to when no bytes are held: the end of the stream once
/// it ended, a refusal once it broke, else nothing yet.
pub fn empty_read(phase: Phase) -> EmptyRead {
    match phase {
        Phase::Ended => EmptyRead::End,
        Phase::Broken => EmptyRead::Gone,
        Phase::Opening | Phase::Open => EmptyRead::Nothing,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EmptyRead {
    /// Nothing has come yet.
    Nothing,
    /// The far end finished: a read returns no bytes, the end of the stream.
    End,
    /// The tunnel failed: a read is refused as having no transport.
    Gone,
}

/// The streams this service names at a proxy: 1 to 23. Both proxies give
/// one caller 24, stream 0 being the one a frame naming none is, and refuse
/// a frame that names stream 0 (nonos_route_link stream_on.rs).
pub const STREAMS: core::ops::Range<u32> = 1..24;

/// The lowest stream not in `used`, or None when every one is taken.
pub fn free_stream(used: impl Iterator<Item = u32> + Clone) -> Option<u32> {
    STREAMS.clone().find(|s| !used.clone().any(|u| u == *s))
}

/// How soon the serve loop must come back to its tunnels: at once while one
/// is opening or has bytes to carry out (`busy`), at the idle gap while one
/// is open and quiet, and not for them at all with none open.
pub fn wait_for(busy: bool, open: bool) -> Option<u64> {
    match (busy, open) {
        (true, _) => Some(BUSY_WAIT_MS),
        (false, true) => Some(IDLE_ASK_MS as u64),
        (false, false) => None,
    }
}

/// The wait of the loop while a tunnel opens or sends: one proxy slice.
pub const BUSY_WAIT_MS: u64 = 2;

/// How long an open tunnel that brought nothing waits before its proxy is
/// asked again: the readers of the gap nonos_route_link keep.
pub const IDLE_ASK_MS: i64 = 25;
