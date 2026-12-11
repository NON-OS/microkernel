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

//! The store of a machine: for each listing id the LISTING or TOMBSTONE with the
//! highest seq, and the latest HELLO of each publisher, each kept as the bytes
//! it came in, so it is forwarded unchanged. Records past their expiry are
//! dropped by expire() and never forwarded.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::error::Error;
use crate::record::{Body, Kind};
use crate::verify::verify;

/// The standing of a record against another for the same id: its seq, then its
/// kind, so at an equal seq a TOMBSTONE outranks a LISTING and two stores
/// that hold different records never look alike.
pub fn rank(seq: u64, kind: Kind) -> u128 {
    (u128::from(seq) << 8) | kind as u128
}

/// A held record: whose, which kind, its seq and expiry, and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub publisher: [u8; 32],
    pub kind: Kind,
    pub seq: u64,
    pub expiry_ms: u64,
    pub bytes: Vec<u8>,
}

/// What apply() took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    Listing([u8; 32]),
    Tombstone([u8; 32]),
    Hello([u8; 32]),
}

#[derive(Default)]
pub struct Store {
    pub(crate) items: BTreeMap<[u8; 32], Held>,
    pub(crate) hellos: BTreeMap<[u8; 32], Held>,
}

impl Store {
    pub fn new() -> Self {
        Store::default()
    }

    /// `bytes` verified at `now_ms`, then held if the rules of the store take it
    /// (store_rules.rs). A refused record changes nothing.
    pub fn apply(&mut self, bytes: Vec<u8>, now_ms: u64) -> Result<Applied, Error> {
        let r = verify(&bytes, now_ms)?;
        let held = |kind| Held { publisher: r.publisher.ed25519, kind, seq: r.seq, expiry_ms: r.expiry_ms, bytes };
        match &r.body {
            Body::Hello { .. } => {
                let key = r.publisher.ed25519;
                if self.hellos.get(&key).is_some_and(|h| h.seq >= r.seq) {
                    return Err(Error::Stale);
                }
                self.hellos.insert(key, held(Kind::Hello));
                Ok(Applied::Hello(key))
            }
            Body::Listing { listing_id, .. } | Body::Tombstone { listing_id, .. } => {
                let id = *listing_id;
                self.admit(&id, &r)?;
                let kind = r.kind();
                self.items.insert(id, held(kind));
                Ok(if kind == Kind::Listing { Applied::Listing(id) } else { Applied::Tombstone(id) })
            }
        }
    }

    /// Drops every record whose expiry is at or before `now_ms`.
    pub fn expire(&mut self, now_ms: u64) {
        self.items.retain(|_, h| h.expiry_ms > now_ms);
        self.hellos.retain(|_, h| h.expiry_ms > now_ms);
    }

    pub fn get(&self, listing_id: &[u8; 32]) -> Option<&Held> {
        self.items.get(listing_id)
    }

    /// The listings held: what a district is drawn from.
    pub fn listings(&self) -> impl Iterator<Item = &Held> {
        self.items.values().filter(|h| h.kind == Kind::Listing)
    }

    pub fn hello(&self, publisher: &[u8; 32]) -> Option<&Held> {
        self.hellos.get(publisher)
    }

    /// Every listing id held with the rank of its record, in id order: the set
    /// two stores reconcile.
    pub fn ranks(&self) -> Vec<([u8; 32], u128)> {
        self.items.iter().map(|(k, h)| (*k, rank(h.seq, h.kind))).collect()
    }
}
