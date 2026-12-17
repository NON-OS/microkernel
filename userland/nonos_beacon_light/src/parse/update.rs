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

//! The beacon API answers: a bootstrap, the updates of a range of periods,
//! and a finality update, each {"version", "data"}. Only the versions whose
//! shapes and branch depths this client reads are taken.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::committee::{SyncCommittee, COMMITTEE};
use crate::error::LightError;
use crate::json::{items, string};
use crate::parse::fields::{branch, dec_u64, hex, hex_text, value};
use crate::parse::header::light_header;
use crate::update::{Aggregate, Bootstrap, Update};

/// Updates a node sends for one request at most (the beacon API cap).
pub const UPDATES_MOST: usize = 128;

pub fn parse_bootstrap(body: &[u8]) -> Result<Bootstrap, LightError> {
    let data = data(body)?;
    Ok(Bootstrap {
        header: light_header(value(data, b"header")?)?,
        committee: committee(value(data, b"current_sync_committee")?)?,
        committee_branch: branch(data, b"current_sync_committee_branch")?,
    })
}

pub fn parse_updates(body: &[u8]) -> Result<Vec<Update>, LightError> {
    let all = items(body, UPDATES_MOST).ok_or(LightError::Json)?;
    all.iter().map(|one| update(data(one)?, true)).collect()
}

pub fn parse_finality(body: &[u8]) -> Result<Update, LightError> {
    update(data(body)?, false)
}

fn data(body: &[u8]) -> Result<&[u8], LightError> {
    match crate::parse::fields::text(body, b"version")? {
        b"electra" | b"fulu" => value(body, b"data"),
        _ => Err(LightError::Fork),
    }
}

fn update(data: &[u8], with_next: bool) -> Result<Update, LightError> {
    let next = if with_next {
        Some((
            committee(value(data, b"next_sync_committee")?)?,
            branch(data, b"next_sync_committee_branch")?,
        ))
    } else {
        None
    };
    let sync = value(data, b"sync_aggregate")?;
    Ok(Update {
        attested: light_header(value(data, b"attested_header")?)?,
        next,
        finalized: light_header(value(data, b"finalized_header")?)?,
        finality_branch: branch(data, b"finality_branch")?,
        aggregate: Aggregate {
            bits: hex(sync, b"sync_committee_bits")?,
            signature: hex(sync, b"sync_committee_signature")?,
            signature_slot: dec_u64(data, b"signature_slot")?,
        },
    })
}

fn committee(obj: &[u8]) -> Result<SyncCommittee, LightError> {
    let keys = items(value(obj, b"pubkeys")?, COMMITTEE).ok_or(LightError::Json)?;
    let keys: Vec<[u8; 48]> = keys
        .iter()
        .map(|k| hex_text(string(k).ok_or(LightError::Json)?))
        .collect::<Result<_, _>>()?;
    let pubkeys: Box<[[u8; 48]; COMMITTEE]> =
        keys.into_boxed_slice().try_into().map_err(|_| LightError::Json)?;
    Ok(SyncCommittee { pubkeys, aggregate: hex(obj, b"aggregate_pubkey")? })
}
