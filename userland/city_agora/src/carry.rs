// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Reviews carried between cities. A city sends each peer the reviews
//! written on its own machine, each once, a few at a time; it takes from
//! peers only so many an hour, from each and from all together, so no peer
//! and no crowd of made-up addresses floods its market. A review is
//! forwarded to nothing but the market of this machine, which checks it.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::agora::{Agora, Send};
use crate::bound::Bound;
pub use crate::bound::{PER_PEER, PER_WINDOW, WINDOW_MS};
use crate::frame::{Body, Frame, RECORD_MAX};

/// Frames of reviews one share sends at most.
pub const SENDS_PER_SHARE: usize = 16;
/// Reviews remembered as sent to a peer; past it, or a window on, all are
/// sent again once, so a frame the mixnet lost is carried again.
pub const SENT_MAX: usize = 4096;
const MAGIC: &[u8] = b"NRV1";

#[derive(Debug, Default)]
pub struct Carry {
    bound: Bound,
    sent: BTreeSet<[u8; 32]>,
    sent_from: u64,
}

impl Carry {
    /// Whether a review from `peer` is taken now: it starts as a review,
    /// and neither the peer nor all peers are past their share (bound.rs).
    pub fn take(&mut self, peer: [u8; 32], record: &[u8], now: u64) -> bool {
        record.starts_with(MAGIC) && self.bound.take(peer, now)
    }
}

impl Agora {
    /// Frames carrying the reviews written here to each peer that has not
    /// had them, `SENDS_PER_SHARE` at most; none before this city knows its
    /// own address. A review too long for one frame stays here.
    pub fn share(&mut self, records: &[Vec<u8>], now: u64) -> Vec<Send> {
        let Some(me) = self.me else { return Vec::new() };
        let c = &mut self.carry;
        if now.saturating_sub(c.sent_from) >= WINDOW_MS || now < c.sent_from {
            (c.sent_from, c.sent) = (now, BTreeSet::new());
        }
        let fits = |r: &&Vec<u8>| !r.is_empty() && r.len() <= RECORD_MAX;
        let mut out = Vec::new();
        for peer in self.peers.iter().map(|p| p.address) {
            for record in records.iter().filter(fits) {
                if out.len() >= SENDS_PER_SHARE {
                    return out;
                }
                let tag = nonos_hash::sha256(&[&peer.peer()[..], record].concat());
                if self.carry.sent.len() >= SENT_MAX {
                    self.carry.sent.clear();
                }
                if self.carry.sent.insert(tag) {
                    let body = Body::Review { from: me, record: record.clone() };
                    out.push((peer, Frame { request: 0, body }));
                }
            }
        }
        out
    }
}
