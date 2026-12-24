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

//! What a client is told when nothing can play its sound. With no driver,
//! a tone, PCM block or stream feed was answered E_INVAL, as if the request
//! were malformed. A stream fed while the driver had lost its device and
//! refused every start filled its ring, and then every feed was answered
//! E_AGAIN: the player waited on it for good, showing a track that played
//! nothing. Each is now E_NODEV, which a client answers by asking for the
//! output status and showing why. Pure, so audio_proto_proofs holds it.

use super::proto::{E_AGAIN, E_INVAL, E_NODEV, E_OK};
use super::proto::{OP_FEED_PCM, OP_PLAY_PCM, OP_PLAY_TONE, OP_STOP};
use super::proto::{OUTPUT_NOT_ANSWERING, OUTPUT_READY};

/// The status a request of `op` gets while there is no driver to play on:
/// one that plays, or stops playing, is no device; one naming a stream that
/// cannot exist, or no op at all, is E_INVAL.
pub fn no_sink_status(op: u16) -> i32 {
    match op {
        OP_PLAY_TONE | OP_PLAY_PCM | OP_FEED_PCM | OP_STOP => E_NODEV,
        _ => E_INVAL,
    }
}

/// Whether output `code` plays, or may: a driver that did not answer in
/// time may still be bringing its controller up.
pub fn may_play(code: u32) -> bool {
    matches!(code, OUTPUT_READY | OUTPUT_NOT_ANSWERING)
}

/// A feed's status, from the stream ring's answer `ring`. A full ring while
/// the driver's stream is stopped (`running` false) drains only once the
/// driver plays: if the output says it cannot (`output`, asked only then),
/// the feed is no device instead of a wait that never ends.
pub fn feed_status(ring: i32, running: bool, output: impl FnOnce() -> u32) -> i32 {
    if ring == E_AGAIN && !running && !may_play(output()) {
        return E_NODEV;
    }
    ring
}

/// A tone's or PCM block's status, from the driver's answer to its write:
/// played, no device when the driver lost it, else E_INVAL as before.
pub fn forward_status(driver: i32) -> i32 {
    match driver {
        0 => E_OK,
        E_NODEV => E_NODEV,
        _ => E_INVAL,
    }
}
