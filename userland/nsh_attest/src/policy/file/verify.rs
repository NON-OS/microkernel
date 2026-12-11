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

//! Opening a policy file: the shape, the pinned key, both signature
//! halves, the serial against the highest one this client has opened,
//! the order of every list, and the policy rules, in that order. A file
//! that fails any of them is refused whole.

use super::item::Host;
use super::parse::parse;
use crate::policy::{Policy, PolicyError};
use alloc::vec::Vec;
use nonos_ed25519::Signature;
use nsh_crypto::{labelled, Label};

/// Why a policy file is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileError {
    /// The bytes are not an `nsh-client-policy/1` file.
    Format,
    /// The signer is not the key this client pins.
    Anchor,
    /// A signature half does not verify.
    Signature,
    /// The serial is below the highest one this client has opened.
    Rollback,
    /// The authorities, withdrawn enrolments or hosts are not strictly
    /// ascending (by key id, by digest, by name).
    Order,
    /// The policy itself breaks a rule of `Policy::new`.
    Policy(PolicyError),
}

/// What an opened file gives the client.
pub struct Opened {
    /// The fleet policy the attestation checks read.
    pub policy: Policy,
    /// The serial of this file; the caller keeps the highest it opened.
    pub serial: u64,
    /// When the file was issued, in Unix milliseconds, as its signer says.
    pub issued_ms: u64,
    /// The hosts, ascending by name.
    pub hosts: Vec<Host>,
}

impl Opened {
    /// The host with this name, which the caller has lowercased.
    pub fn host(&self, name: &str) -> Option<&Host> {
        self.hosts.iter().find(|h| h.name == name)
    }
}

fn ascending<T, K: Ord>(items: &[T], key: impl Fn(&T) -> K) -> bool {
    items.windows(2).all(|w| key(&w[0]) < key(&w[1]))
}

/// Opens `file` under the pinned key id `anchor`. `min_serial` is the
/// highest serial this client has opened before, or 0.
pub fn open(file: &[u8], anchor: &[u8; 32], min_serial: u64) -> Result<Opened, FileError> {
    let b = parse(file).ok_or(FileError::Format)?;
    if b.signer.id() != anchor {
        return Err(FileError::Anchor);
    }
    let digest = labelled(Label::ClientPolicy, b.signed);
    let (ed, ml) = b.sig.split_at(64);
    let ed: &[u8; 64] = ed.try_into().map_err(|_| FileError::Format)?;
    let ml: &[u8; nonos_mldsa65::SIG_LEN] = ml.try_into().map_err(|_| FileError::Format)?;
    let ed_ok = nonos_ed25519::verify(&b.signer.ed, &digest, &Signature::from_bytes(ed));
    if !(ed_ok && nonos_mldsa65::verify(&b.signer.ml, &digest, ml)) {
        return Err(FileError::Signature);
    }
    if b.serial < min_serial {
        return Err(FileError::Rollback);
    }
    if !ascending(&b.authorities, |a| *a.id())
        || !ascending(&b.revoked, |d| *d)
        || !ascending(&b.hosts, |h| h.name.clone())
    {
        return Err(FileError::Order);
    }
    let policy =
        Policy::new(b.fleet_id, b.authorities, b.releases, b.revoked).map_err(FileError::Policy)?;
    Ok(Opened { policy, serial: b.serial, issued_ms: b.issued_ms, hosts: b.hosts })
}
