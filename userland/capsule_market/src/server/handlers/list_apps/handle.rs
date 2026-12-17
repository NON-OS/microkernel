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

extern crate alloc;

use alloc::vec::Vec;

use crate::chain_hosts::Host;
use crate::clock::now_ms;
use crate::install_ready::{self, trust};
use crate::protocol::{Request, E_MSGSIZE, E_NODATA};
use crate::server::error::reply_status;
use crate::server::lp::{write_count, write_lp};
use crate::server::payload::{body_slot, reply_with_body};
use crate::store::{Accepted, Store};
use crate::work::WorkCache;

pub(crate) fn handle(store: &Store, work: &mut WorkCache, req: &Request, tx: &mut [u8]) {
    if store.sources().next().is_none() {
        return reply_status(tx, req, E_NODATA);
    }
    let Some(body) = encode(store, work) else {
        return reply_status(tx, req, E_MSGSIZE);
    };
    let body_len = body.len();
    let slot = match body_slot(tx, body_len) {
        Some(s) => s,
        None => return reply_status(tx, req, E_MSGSIZE),
    };
    slot.copy_from_slice(&body);
    reply_with_body(tx, req, body_len);
}

/// Every listing of every source, the operator catalogue first, with
/// whether any of its releases is ready; None when a count or a field is too
/// long for the u32 the wire gives it.
fn encode(store: &Store, work: &mut WorkCache) -> Option<Vec<u8>> {
    let mut body: Vec<u8> = Vec::new();
    write_count(&mut body, store.sources().map(|a| a.index.entries.len()).sum())?;
    for accepted in store.sources() {
        encode_source(&mut body, accepted, work)?;
    }
    Some(body)
}

/// A release no operator signed is ready only from the chain, read on the
/// chain it is sold on (install_ready/trust.rs); asking here queues the reads.
fn encode_source(body: &mut Vec<u8>, accepted: &Accepted, work: &mut WorkCache) -> Option<()> {
    let now = now_ms() / 1000;
    for (entry_index, entry) in accepted.index.entries.iter().enumerate() {
        let any_ready = entry.releases.iter().enumerate().any(|(release_index, rel)| {
            let publisher_ok = accepted.publisher_signature_verified(entry_index, release_index);
            let signed = accepted.signature_verified;
            let trust = trust(&Host, work, signed, entry, rel, None, now);
            install_ready::ready(trust, entry, rel, publisher_ok, accepted.built_here)
        });
        write_lp(body, entry.listing_id.as_bytes())?;
        body.extend_from_slice(&entry.capsule_id);
        write_lp(body, entry.name.as_bytes())?;
        body.push(any_ready as u8);
    }
    Some(())
}
