// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! How many reviews a city takes from peers in a window: from each peer
//! and from all together, so no peer and no crowd of made-up addresses
//! floods its market. Lean: formal/Formal/Agora/Bound.lean, tied to this
//! file by formal/scripts/bound_diff.sh.

use alloc::collections::BTreeMap;

/// Reviews taken from one peer address in a window.
pub const PER_PEER: u32 = 32;
/// Reviews taken from all peers together in a window.
pub const PER_WINDOW: u32 = 256;
pub const WINDOW_MS: u64 = 3_600_000;

#[derive(Debug, Default)]
pub struct Bound {
    window_from: u64,
    taken: u32,
    /// Taken this window by peer. An entry is made only by a take, so it
    /// holds at most PER_WINDOW.
    by_peer: BTreeMap<[u8; 32], u32>,
}

impl Bound {
    /// Whether one more review from `peer` is taken now. A window starts
    /// when the last one is an hour old or the clock went back.
    pub fn take(&mut self, peer: [u8; 32], now: u64) -> bool {
        if now.saturating_sub(self.window_from) >= WINDOW_MS || now < self.window_from {
            (self.window_from, self.taken) = (now, 0);
            self.by_peer.clear();
        }
        let from_peer = self.by_peer.get(&peer).copied().unwrap_or(0);
        if self.taken >= PER_WINDOW || from_peer >= PER_PEER {
            return false;
        }
        self.taken += 1;
        self.by_peer.insert(peer, from_peer + 1);
        true
    }
}
