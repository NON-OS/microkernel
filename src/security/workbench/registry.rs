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

//! Every workbench this boot has made, by id.
//!
//! Ids count up from 1 and are never reused, so a label left on a process
//! can never come to name a newer workbench and inherit its grants. A revoked
//! workbench's record stays, revoked, for the same reason.

use alloc::collections::BTreeMap;
use spin::Mutex;

use super::consent::Consent;
use super::rule::caps::GRANTABLE;
use super::rule::record::{self, Record, Refusal};

/// The most workbenches one boot makes. Each is a person's deliberate act;
/// a count past this is a loop, not a person.
pub const MAX_WORKBENCHES: u64 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryError {
    /// No workbench has this id.
    Unknown,
    /// This boot has made `MAX_WORKBENCHES` already.
    Exhausted,
    /// The kernel's generator gave no identity, so none is made.
    NoEntropy,
    /// The workbench was paused, resumed or revoked since the person was
    /// asked: what they approved is not what it now is.
    Stale,
    Refused(Refusal),
}

struct Registry {
    next: u64,
    records: BTreeMap<u64, Record>,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry { next: 1, records: BTreeMap::new() });

/// Make a workbench, on a person's approval. Returns its id.
pub fn create(_approved: Consent) -> Result<u64, RegistryError> {
    // Reached from system calls with interrupts masked, so a CPU waiting here
    // answers TLB shootdowns while it spins.
    // Drawn before the lock: the generator takes locks of its own.
    let identity = identity().ok_or(RegistryError::NoEntropy)?;
    let mut reg = crate::smp::lock_responsive(&REGISTRY);
    let id = reg.next;
    if id > MAX_WORKBENCHES {
        return Err(RegistryError::Exhausted);
    }
    reg.next = id + 1;
    reg.records.insert(id, Record::with_identity(identity));
    drop(reg);
    super::gate::note_created();
    Ok(id)
}

/// The record for `id`, copied out, so no lock is held while a caller uses it.
pub fn record(id: u64) -> Option<Record> {
    crate::smp::lock_responsive(&REGISTRY).records.get(&id).copied()
}

fn change(
    id: u64,
    f: impl FnOnce(Record) -> Result<Record, Refusal>,
) -> Result<Record, RegistryError> {
    change_at(id, None, f)
}

/// `change`, refused as Stale unless the record is still at `generation`
/// when one is given: checked under the same hold the change is made in.
fn change_at(
    id: u64,
    generation: Option<u64>,
    f: impl FnOnce(Record) -> Result<Record, Refusal>,
) -> Result<Record, RegistryError> {
    let mut reg = crate::smp::lock_responsive(&REGISTRY);
    let slot = reg.records.get_mut(&id).ok_or(RegistryError::Unknown)?;
    if generation.is_some_and(|g| g != slot.generation) {
        return Err(RegistryError::Stale);
    }
    let next = f(*slot).map_err(RegistryError::Refused)?;
    *slot = next;
    Ok(next)
}

/// Grant `grants`, on a person's approval given while the workbench was at
/// `generation`: widening.
pub fn grant(
    id: u64,
    generation: u64,
    grants: u64,
    _approved: Consent,
) -> Result<Record, RegistryError> {
    change_at(id, Some(generation), |r| record::grant(r, grants, GRANTABLE))
}

/// Allow the members to reach `port`, on a person's approval given while
/// the workbench was at `generation`: widening.
pub fn allow(
    id: u64,
    generation: u64,
    port: u32,
    _approved: Consent,
) -> Result<Record, RegistryError> {
    change_at(id, Some(generation), |r| record::allow(r, port))
}

/// Revoke for good. Narrowing: no approval needed.
pub fn revoke(id: u64) -> Result<Record, RegistryError> {
    change(id, |r| Ok(record::revoke(r)))
}

/// Stop, keeping the epoch and the grants. Narrowing.
pub fn pause(id: u64) -> Result<Record, RegistryError> {
    change(id, |r| Ok(record::pause(r)))
}

/// Resume a stopped workbench. Narrowing back to where the person left it.
pub fn resume(id: u64) -> Result<Record, RegistryError> {
    change(id, record::resume)
}

/// The person grants the members of `id` a forge credential for the host
/// whose lowercase name hashes to `host`, approved while the workbench was
/// at `generation`. A widening, so it takes a Consent.
pub fn grant_cred(
    id: u64,
    generation: u64,
    host: [u8; 32],
    _approved: Consent,
) -> Result<Record, RegistryError> {
    change_at(id, Some(generation), |r| record::grant_cred(r, host))
}

/*
 * Sixteen bytes from the generator CryptoRandom serves, falling back as it
 * does to the hardware generator; None when neither gives any, since an
 * identity two workbenches could share would bind nothing.
 */
fn identity() -> Option<[u8; 16]> {
    let mut out = [0u8; 16];
    if crate::security::entropy_capsule::fast::fill(&mut out) {
        return Some(out);
    }
    crate::security::crypto::random::try_fill_random(&mut out).ok()?;
    Some(out)
}
