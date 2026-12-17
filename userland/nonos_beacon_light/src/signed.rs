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

//! The checks every update must pass before it is believed or applied: the
//! slots in order, a committee the store holds for the signature period,
//! each branch reaching its root, and a two thirds signature.

use crate::bls::verify;
use crate::committee::SyncCommittee;
use crate::domain::{period, signing_root};
use crate::error::LightError;
use crate::gindex::{FINALIZED_ROOT, NEXT_SYNC_COMMITTEE};
use crate::header::LightHeader;
use crate::ssz::branch;
use crate::update::Update;

/// Every check of `u` that does not depend on what it would change, against
/// a store finalized at `held` with committees `current` and `next`.
pub fn signed(
    held: &LightHeader,
    current: &SyncCommittee,
    next: Option<&SyncCommittee>,
    u: &Update,
) -> Result<(), LightError> {
    let (attested, finalized) = (&u.attested.beacon, &u.finalized.beacon);
    if u.aggregate.signature_slot <= attested.slot || attested.slot < finalized.slot {
        return Err(LightError::Order);
    }
    let store_period = period(held.beacon.slot);
    let signature_period = period(u.aggregate.signature_slot);
    let committee = if signature_period == store_period {
        current
    } else if Some(signature_period) == store_period.checked_add(1) {
        next.ok_or(LightError::Period)?
    } else {
        return Err(LightError::Period);
    };
    let finality =
        branch(finalized.root(), &u.finality_branch, FINALIZED_ROOT, &attested.state_root);
    let next = u.next.as_ref().is_none_or(|(c, nodes)| {
        branch(c.root(), nodes, NEXT_SYNC_COMMITTEE, &attested.state_root)
    });
    if !u.attested.holds_execution() || !u.finalized.holds_execution() || !finality || !next {
        return Err(LightError::Branch);
    }
    let root = signing_root(&attested.root(), u.aggregate.signature_slot)?;
    verify(committee, &u.aggregate.bits, &u.aggregate.signature, &root)
}
