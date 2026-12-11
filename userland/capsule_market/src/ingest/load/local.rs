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

//! A listing a developer published on this machine (`nonos dev publish`):
//! a one-entry index the developer key signs as both its operator and the
//! publisher of its releases. It never counts as signed by the operator, so
//! its index signature gate stays failed and it is listed but not ready to
//! install; and a release that claims the operator validated it is refused,
//! since only the operator catalogue may say so. Its listing id must be in
//! the community namespace, so it never shows as an app of the system.

use nonos_marketplace_abi::{decode_index, ValidationStatus};

use super::verify_publisher_signatures::verify_publisher_signatures;
use super::Verified;
use crate::ingest::IngestError;
use crate::verify::{Verdict, Verifier};

const COMMUNITY: &str = "community.";

pub fn load_local<V: Verifier>(blob: &[u8], verifier: &V) -> Result<Verified, IngestError> {
    let decoded = decode_index(blob).map_err(|_| IngestError::Malformed)?;
    let index = &decoded.index;
    let [entry] = index.entries.as_slice() else { return Err(IngestError::Malformed) };
    if !entry.listing_id.starts_with(COMMUNITY) {
        return Err(IngestError::Malformed);
    }
    if entry.publisher_pubkey != index.operator_pubkey {
        return Err(IngestError::Malformed);
    }
    if entry.releases.iter().any(|r| r.validation.status == ValidationStatus::Validated) {
        return Err(IngestError::Malformed);
    }
    let verdict =
        verifier.verify(decoded.signed_bytes, &index.index_signature, &index.operator_pubkey);
    if verdict != Verdict::Accepted {
        return Err(IngestError::SignatureRefused);
    }
    let publisher_signature_verified = verify_publisher_signatures(index, verifier);
    Ok(Verified { index: decoded.index, signature_verified: false, publisher_signature_verified })
}
