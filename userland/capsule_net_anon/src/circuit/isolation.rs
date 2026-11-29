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

//! Which streams may share a circuit: the rule, over plain values, so the
//! proofs hold it.
//!
//! An exit sees every stream on a circuit, and a circuit's streams arrive
//! from one guard down one path, so two streams on one circuit are linked by
//! anyone who sees that exit. Two apps must never be linked that way. Every
//! stream carries an isolation key, and a circuit takes the key of the first
//! stream sent down it and keeps it until it is torn down: after that only
//! streams with the same key ride it. A circuit no stream has ridden yet is
//! bound to nothing and may be taken by any key.
//!
//! The key is the caller's pid, which the kernel attests and the caller
//! cannot choose, and a tag the caller may add to divide its own streams
//! further: a program that carries several apps (the Linux capsule, one tag
//! per guest program) or several sites (the browser, one tag per first-party
//! site). A tag never joins two pids: the pid is always half of the key. This
//! is Tor's IsolateSOCKSAuth, with the caller's identity always included.

/// Bytes of the tag kept: the first sixteen of a SHA-256 over what the caller
/// gave (server/isolation_tag.rs).
pub const TAG_BYTES: usize = 16;

/// The tag of a stream whose caller gave none.
pub const NO_TAG: [u8; TAG_BYTES] = [0; TAG_BYTES];

/// Whose a stream is, for the purpose of which circuit it may ride.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Isolation {
    /// The caller's pid, as the kernel gave it with the request.
    pub pid: u32,
    pub tag: [u8; TAG_BYTES],
}

impl Isolation {
    /// A caller's streams with no tag: isolated from every other caller.
    pub const fn of_pid(pid: u32) -> Self {
        Self { pid, tag: NO_TAG }
    }
}

/// Whether a stream with key `stream` may ride a circuit bound to `bound`.
pub fn may_ride(bound: Option<Isolation>, stream: Isolation) -> bool {
    match bound {
        None => true,
        Some(key) => key == stream,
    }
}

/// Bind a circuit to the key of the stream about to be sent down it; false,
/// and the stream is not sent, when it is bound to another key already.
pub fn bind(bound: &mut Option<Isolation>, stream: Isolation) -> bool {
    match bound {
        None => {
            *bound = Some(stream);
            true
        }
        Some(key) => *key == stream,
    }
}
