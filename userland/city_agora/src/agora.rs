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
//! What a city keeps of the Agora: the peers it has heard from, its visits
//! to them, and whether its user lets others visit. What it learns becomes
//! records for its own log (`Note`), and what it must say goes out as
//! frames to an address (`Send`). The capsule only carries them.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::address::Address;
use crate::frame::{Body, Frame};
use crate::visit::Visit;

/// The peers a city remembers.
pub const PEERS_MAX: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peer {
    pub address: Address,
    pub name: String,
    pub log_id: [u8; 16],
    pub records: u64,
    pub heard_ms: u64,
}

/// A record the city writes of what happened in the Agora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    Message { inbound: bool, peer: [u8; 32], digest: [u8; 32], text: String },
    Visit { inbound: bool, peer: [u8; 32], city: [u8; 16], through_seq: u64 },
}

pub type Send = (Address, Frame);

#[derive(Debug, Default)]
pub struct Agora {
    pub me: Option<Address>,
    pub name: String,
    pub open: bool,
    pub peers: Vec<Peer>,
    /// Visits made, by the id of the visited log, with who it belongs to and
    /// where the last ask started.
    pub visits: BTreeMap<[u8; 16], (Address, Visit, u64)>,
    pub refused: Vec<[u8; 16]>,
    /// The reviews taken and sent (carry.rs).
    pub carry: crate::carry::Carry,
    pub(crate) next: u32,
}

impl Agora {
    pub fn new(name: &str) -> Agora {
        Agora { name: String::from(name), ..Agora::default() }
    }

    pub(crate) fn request(&mut self) -> u32 {
        self.next = self.next.wrapping_add(1);
        self.next
    }

    /// Remembers `address`, keeping the latest of what it said.
    pub fn meet(&mut self, address: Address, now: u64) -> &mut Peer {
        let at = match self.peers.iter().position(|p| p.address == address) {
            Some(at) => at,
            None => {
                let full = self.peers.len() == PEERS_MAX;
                let oldest = self.peers.iter().enumerate().min_by_key(|(_, p)| p.heard_ms);
                if let Some((at, _)) = oldest.filter(|_| full) {
                    self.peers.remove(at);
                }
                let blank = Peer {
                    address,
                    name: String::new(),
                    log_id: [0; 16],
                    records: 0,
                    heard_ms: now,
                };
                self.peers.push(blank);
                self.peers.len() - 1
            }
        };
        let peer = &mut self.peers[at];
        peer.heard_ms = now;
        peer
    }

    /// An ask to see `peer` log, from where the last visit stands.
    pub fn visit(&mut self, peer: Address, log_id: [u8; 16]) -> Option<Send> {
        let me = self.me?;
        let entry = self.visits.entry(log_id).or_insert_with(|| (peer, Visit::new(log_id), 0));
        entry.2 = entry.1.wanted();
        let offset = entry.2;
        Some((
            peer,
            Frame { request: self.request(), body: Body::VisitAsk { from: me, log_id, offset } },
        ))
    }
}
