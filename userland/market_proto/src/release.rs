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

//! The release a listing would install, as `OP_GET_RELEASE` returns it:
//! release id, manifest hash, package hash, package url, publisher
//! signature, arches, minimum kernel ABI, capabilities, validation status,
//! validation note, validator, when it validated, the escrow fields and the
//! proof anchors (release_anchors).

use alloc::vec::Vec;

use super::lp::{lp, skip, skip_list};
use super::release_anchors::tail;

pub struct Release {
    /// The release id, such as "linux.htop@3.3.0".
    pub version: Vec<u8>,
    /// The validation note of the operator, such as the size it hashed.
    pub note: Vec<u8>,
    /// BLAKE3 of the package: what a review names the release it is of by.
    pub package: [u8; 32],
    /// The proof anchors of a schema 3 release, empty for one without them.
    /// For an app built on this machine: the recipe digest (0), BLAKE3-256
    /// of the start tag (1) and the developer root (2).
    pub proof_anchors: Vec<[u8; 32]>,
}

impl Release {
    /// The version alone: what follows the last `@` of the release id.
    pub fn short_version(&self) -> &[u8] {
        self.version.rsplit(|b| *b == b'@').next().unwrap_or(&self.version)
    }
}

pub fn parse_release(body: &[u8]) -> Option<Release> {
    let (version, at) = lp(body, 0)?;
    let at = skip(body, at, 32)?;
    let package: [u8; 32] = body.get(at..at.checked_add(32)?)?.try_into().ok()?;
    // The url is provenance the installer checks; a client does not show it.
    let at = skip(body, at, 32)?;
    let (_, at) = lp(body, at)?;
    let (_, at) = lp(body, at)?;
    let at = skip(body, skip_list(body, at)?, 4)?;
    let at = skip(body, skip_list(body, at)?, 1)?;
    let (note, at) = lp(body, at)?;
    let (_, proof_anchors) = tail(body, at)?;
    Some(Release { version: version.to_vec(), note: note.to_vec(), package, proof_anchors })
}
