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

//! What arrives once per packet, counted instead of said: a line each was
//! tens of thousands a boot, almost all of it our own cover coming back.
//! The counts are said with the sender's minute line, and only when one of
//! them changed since the last. No address, name or size goes in them.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// The kinds counted, in the order the minute line says them.
#[derive(Clone, Copy)]
pub enum Kind {
    /// The gateway's word that it took a packet we sent.
    GatewaySend,
    /// A frame read from the gateway link.
    FrameIn,
    /// A message the gateway pushed to us.
    Pushed,
    /// An acknowledgement of a fragment not waiting: a cover packet's.
    AckAgain,
    /// A push no key opens while no reply block is out: our own loop cover.
    OwnLoopBack,
    /// A push no key opens while reply blocks are out.
    Unopened,
    /// Mail for this address while no session listens for it.
    Unheard,
}

pub const KINDS: usize = 7;

static COUNTS: [AtomicU64; KINDS] = [const { AtomicU64::new(0) }; KINDS];
static OWN_LOOP_SAID: AtomicBool = AtomicBool::new(false);

/// One more of `kind`.
pub fn count(kind: Kind) {
    COUNTS[kind as usize].fetch_add(1, Ordering::Relaxed);
}

/// Whether this is the first of our own loop covers back, said once.
pub fn first_own_loop() -> bool {
    !OWN_LOOP_SAID.swap(true, Ordering::Relaxed)
}

/// The counts since the last call, from zero again.
pub fn take() -> [u64; KINDS] {
    core::array::from_fn(|i| COUNTS[i].swap(0, Ordering::Relaxed))
}

/// Whether counts taken over a minute are said: only when one changed.
pub fn worth_saying(counts: &[u64; KINDS]) -> bool {
    counts.iter().any(|&n| n != 0)
}
