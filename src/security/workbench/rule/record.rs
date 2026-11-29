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

//! A workbench's record, and the changes the person may make to it, as pure
//! functions: the registry holds the records and calls these, and they are
//! what the extraction lowers for the refinement against the formal model's
//! `grant`, `revoke`, `pause` and `resume` steps.

/// The most endpoints one workbench may be allowed. The allowlist is checked
/// on every send a member makes, so it stays short and bounded.
pub const MAX_ALLOWED: usize = 16;

/// The most hosts one workbench may be granted a forge credential for.
pub const MAX_CREDS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    /// Revoked for good: nothing of it runs again, and its tags never verify.
    pub revoked: bool,
    /// Stopped by the person, to be resumed with its epoch and grants intact.
    pub paused: bool,
    /// Stamped on every message a member sends; a message stamped under an
    /// older generation is dropped at receive (`rule::send::deliverable`).
    pub generation: u64,
    /// The key epoch tags are minted under; retiring it kills every tag.
    pub epoch: u64,
    /// Capability bits granted beyond the ceiling (`rule::caps::GRANTABLE`).
    pub grants: u64,
    /// Service ports the members may reach outside their own workbench.
    pub allow: [u32; MAX_ALLOWED],
    pub allowed: usize,
    /// Drawn from the kernel's generator when the workbench is made. Ids
    /// restart at 1 every boot; this does not repeat, so anything sealed to a
    /// workbench (a forge credential) binds to it rather than to the id.
    pub identity: [u8; 16],
    /// Hosts the person granted this workbench a forge credential for, each
    /// as the BLAKE3 hash of its lowercase name: the keyring releases a token
    /// to a member only for a host listed here.
    pub creds: [[u8; 32]; MAX_CREDS],
    pub cred_count: usize,
}

impl Record {
    pub const fn fresh() -> Record {
        Record::with_identity([0; 16])
    }

    pub const fn with_identity(identity: [u8; 16]) -> Record {
        Record {
            revoked: false,
            paused: false,
            generation: 1,
            epoch: 1,
            grants: 0,
            allow: [0; MAX_ALLOWED],
            allowed: 0,
            identity,
            creds: [[0; 32]; MAX_CREDS],
            cred_count: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The workbench was revoked; nothing changes it again.
    Revoked,
    /// A grant may carry only `GRANTABLE` bits.
    NotGrantable,
    /// The allowlist is full.
    Full,
    /// Port 0 names no endpoint.
    NoPort,
}

/// The shell's grant: `grants` replaces the workbench's grants. Members are
/// re-cut from their stored requests by the caller of this, not here.
pub fn grant(r: Record, grants: u64, grantable: u64) -> Result<Record, Refusal> {
    if r.revoked {
        return Err(Refusal::Revoked);
    }
    if grants & !grantable != 0 {
        return Err(Refusal::NotGrantable);
    }
    Ok(Record { grants, ..r })
}

/// The shell allows the members to reach `port`. Allowing one already on the
/// list changes nothing.
pub fn allow(r: Record, port: u32) -> Result<Record, Refusal> {
    if r.revoked {
        return Err(Refusal::Revoked);
    }
    if port == 0 {
        return Err(Refusal::NoPort);
    }
    if allows(&r, port) {
        return Ok(r);
    }
    if r.allowed >= MAX_ALLOWED {
        return Err(Refusal::Full);
    }
    let mut next = r;
    next.allow[r.allowed] = port;
    next.allowed = r.allowed + 1;
    Ok(next)
}

/// Whether the members may reach `port`.
pub fn allows(r: &Record, port: u32) -> bool {
    if port == 0 {
        return false;
    }
    let mut i = 0;
    while i < r.allowed && i < MAX_ALLOWED {
        if r.allow[i] == port {
            return true;
        }
        i += 1;
    }
    false
}

/// Revoke for good: the epoch and the generation move on, so no tag minted
/// and no message sent before stays good; the grants, the allowlist and the
/// credential grants go, so nothing sealed to its identity is released again.
/// Saturating, so a record revoked at the top of the range stays revoked.
pub fn revoke(r: Record) -> Record {
    Record {
        revoked: true,
        paused: true,
        generation: r.generation.saturating_add(1),
        epoch: r.epoch.saturating_add(1),
        grants: 0,
        allow: [0; MAX_ALLOWED],
        allowed: 0,
        identity: r.identity,
        creds: [[0; 32]; MAX_CREDS],
        cred_count: 0,
    }
}

/// Stop: members stop running and messages in flight are dropped, but the
/// epoch and the grants stay, so a resumed workbench's own tags still verify.
pub fn pause(r: Record) -> Record {
    Record { paused: true, generation: r.generation.saturating_add(1), ..r }
}

/// The person grants the members a forge credential for the host whose
/// hash is `host`. Granting one already listed changes nothing.
pub fn grant_cred(r: Record, host: [u8; 32]) -> Result<Record, Refusal> {
    if r.revoked {
        return Err(Refusal::Revoked);
    }
    if cred_granted(&r, &host) {
        return Ok(r);
    }
    if r.cred_count >= MAX_CREDS {
        return Err(Refusal::Full);
    }
    let mut next = r;
    next.creds[r.cred_count] = host;
    next.cred_count = r.cred_count + 1;
    Ok(next)
}

/// Whether the members hold a forge credential grant for the host whose
/// hash is `host`.
pub fn cred_granted(r: &Record, host: &[u8; 32]) -> bool {
    let mut i = 0;
    while i < r.cred_count && i < MAX_CREDS {
        if r.creds[i] == *host {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether the keyring may release a forge credential for the host whose
/// hash is `host`: a host was asked about, the workbench is neither paused
/// nor revoked, and the host is granted. No host asked about is no grant.
pub fn grant_for(r: &Record, host: Option<&[u8; 32]>) -> bool {
    match host {
        Some(h) => admits_members(r) && cred_granted(r, h),
        None => false,
    }
}

/// Whether a new member may be made: not once the workbench is revoked, and
/// not while it is paused, since a member made during the pause would run
/// while the rest of its workbench is stopped.
pub fn admits_members(r: &Record) -> bool {
    !r.revoked && !r.paused
}

/// Resume a stopped workbench; a revoked one never resumes.
pub fn resume(r: Record) -> Result<Record, Refusal> {
    if r.revoked {
        return Err(Refusal::Revoked);
    }
    Ok(Record { paused: false, ..r })
}
