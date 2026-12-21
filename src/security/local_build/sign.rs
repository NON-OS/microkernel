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

//! Local build tags: `sign` tags an image digest with granted capabilities
//! under the local key, refusing any beyond `LOCAL_CEILING`, and the check
//! side accepts only tags under the root of this machine.

extern crate alloc;

use alloc::vec::Vec;

use super::error::LocalBuildError;
use super::identity::with_identity;
use super::trailer::{context, decode, encode, tag};
use crate::security::capsule_attest::{Admitted, MeasuredImage};
use crate::security::dev_roots::{authority_for, Authority};

/// Tag the image measured as `digest` so this machine may run it holding
/// `granted_caps`.
pub fn sign(digest: &[u8; 32], granted_caps: u64) -> Result<Vec<u8>, LocalBuildError> {
    /*
     * A tag made here admits a program holding what it names, so it names
     * nothing beyond the local-build ceiling: what every process inherits,
     * and FileSystem, which the file service holds to the root its parent
     * gives it (rules.rs). Minting LocalSign, ProcessSpawn, Network or any
     * scarce right would let a signer hand out authority it cannot be asked
     * to justify.
     */
    if granted_caps & !super::rules::LOCAL_CEILING != 0 {
        return Err(LocalBuildError::ScarceCapability);
    }
    let ctx = context(digest, granted_caps);
    with_identity(|id| encode(&id.root, &tag(&id.key, &ctx))).ok_or(LocalBuildError::NoIdentity)
}

/// The verdict over `image` of the developer slot that enrolled `root`, when
/// `trailer` is the tag of this machine for that image, holding
/// `granted_caps`, under `root`.
#[must_use]
pub fn verify(
    trailer: &[u8],
    image: &MeasuredImage<'_>,
    granted_caps: u64,
    root: &[u8; 32],
) -> Option<Admitted> {
    let authority = developer(root)?;
    tag_admits(trailer, image.digest(), granted_caps, root)?;
    Some(Admitted::of(image, authority))
}

/// The verdict over `image` of `checked`, the developer slot the second
/// step of the tool form admitted, while the local root enrolled now is
/// still that slot: no tag, the start rule admitted the caller.
#[cfg(feature = "nonos-dev-attest")]
pub(crate) fn developer_verdict(image: &MeasuredImage<'_>, checked: Authority) -> Option<Admitted> {
    let live = developer(&super::identity::root()?)?;
    (live == checked).then(|| Admitted::of(image, checked))
}

/// The authority of `root` when a developer slot enrolled it: never the
/// vendor, a release or a root this machine does not hold.
fn developer(root: &[u8; 32]) -> Option<Authority> {
    match authority_for(root) {
        Some(a @ Authority::Developer(_)) => Some(a),
        _ => None,
    }
}

/// Whether `trailer` is the tag of this machine for the image measured as `digest`,
/// holding `granted_caps`, under `root`. Returns the measurement when it is.
///
/// Refused unless `root` is this machine: a root enrolled from
/// elsewhere names a key this kernel does not hold, so no tag here can be
/// checked against it.
pub(crate) fn tag_admits(
    trailer: &[u8],
    digest: &[u8; 32],
    granted_caps: u64,
    root: &[u8; 32],
) -> Option<[u8; 32]> {
    let (carried_root, carried_tag) = decode(trailer)?;
    if carried_root != *root {
        return None;
    }
    let ctx = context(digest, granted_caps);
    let ok = with_identity(|id| {
        /* blake3::Hash compares in constant time. */
        id.root == *root && tag(&id.key, &ctx) == blake3::Hash::from(carried_tag)
    })?;
    if !ok {
        return None;
    }
    let mut measurement = [0u8; 32];
    measurement.copy_from_slice(&ctx[..32]);
    Some(measurement)
}
