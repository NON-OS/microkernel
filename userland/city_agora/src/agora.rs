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
//! to them, and whether its owner lets others visit. What it learns becomes
//! records for its own log (`Note`), and what it must say goes out as
//! frames to an address (`Send`). The capsule only carries them.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::address::Address;
use crate::frame::{Body, Frame, FrameError, TEXT_MAX};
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
                if self.peers.len() == PEERS_MAX {
                    let oldest =
                        (0..self.peers.len()).min_by_key(|i| self.peers[*i].heard_ms).unwrap_or(0);
                    self.peers.remove(oldest);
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

    /// A greeting to every peer: this city log and its length.
    pub fn hello(&mut self, log_id: [u8; 16], records: u64) -> Vec<Send> {
        let Some(me) = self.me else { return Vec::new() };
        let name =
            self.name.as_bytes().iter().copied().take(crate::frame::NAME_MAX).collect::<Vec<u8>>();
        let peers: Vec<Address> = self.peers.iter().map(|p| p.address).collect();
        let mut out = Vec::new();
        for to in peers {
            let body = Body::Hello { from: me, log_id, records, name: name.clone() };
            out.push((to, Frame { request: self.request(), body }));
        }
        out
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

    /// A message to `peer`, and the record of having sent it.
    pub fn say(&mut self, peer: Address, text: &str) -> Result<(Send, Note), FrameError> {
        let me = self.me.ok_or(FrameError::Short)?;
        if text.len() > TEXT_MAX {
            return Err(FrameError::TooLong);
        }
        let frame = Frame {
            request: self.request(),
            body: Body::Message { from: me, text: text.as_bytes().to_vec() },
        };
        let digest = nonos_hash::sha256(&frame.encode()?);
        let note =
            Note::Message { inbound: false, peer: peer.peer(), digest, text: String::from(text) };
        Ok(((peer, frame), note))
    }
}
