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
//! The strict reading of a proposal by the key holder: one whole entry
//! document of the current schema with one release, for this key, under
//! community., unsigned, and exactly the bytes a build here makes from its
//! parts. Every other proposal is refused before anything is signed.

use nonos_marketplace_abi::{decode_entry_document, encode_entry_document, MarketplaceEntry};

use super::fields::{entry, APP_PREFIX};
use super::parts::{plausible, Parts};

/// The largest proposal a key holder reads.
pub const PROPOSAL_MAX: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLong,
    /// Not one whole entry document of the current schema.
    Unreadable,
    /// Not exactly one release with its schema 3 fields.
    Shape,
    /// The entry names another publisher key.
    NotThisKey,
    /// The id is not `community.` and a name.
    NotCommunity,
    /// The release already carries a signature.
    AlreadySigned,
    /// Bytes past what a build here makes: a price, a payee, another id,
    /// another place, or text and phrases no build here writes.
    NotAsBuilt,
}

/*
 * The parts of a decoded proposal, rebuilt into the listing a build here
 * makes: the proposal is taken only when it is exactly those bytes.
 */
fn as_built(e: &MarketplaceEntry, doc: &[u8], key: [u8; 32]) -> Result<(), Refusal> {
    let r = &e.releases[0];
    let Some([recipe, tag_hash, root, receipt]) =
        r.ext.as_ref().map(|x| x.proof_anchors.as_slice())
    else {
        return Err(Refusal::NotAsBuilt);
    };
    let p = Parts {
        name: e.name.clone(),
        manifest_hash: r.manifest_hash,
        package_hash: r.package_hash,
        capabilities: r.required_capabilities.clone(),
        recipe: *recipe,
        tag_hash: *tag_hash,
        trailer_hash: r.zk_trailer_hash,
        root: *root,
        receipt_hash: *receipt,
        publisher_name: e.publisher_name.clone(),
        description: e.description.clone(),
    };
    let same = plausible(&p) && encode_entry_document(&entry(&p, key)) == doc;
    if same {
        Ok(())
    } else {
        Err(Refusal::NotAsBuilt)
    }
}

pub(super) fn checked(doc: &[u8], key: [u8; 32]) -> Result<MarketplaceEntry, Refusal> {
    if doc.len() > PROPOSAL_MAX {
        return Err(Refusal::TooLong);
    }
    let e = decode_entry_document(doc).map_err(|_| Refusal::Unreadable)?;
    if e.releases.len() != 1 || e.releases[0].ext.is_none() {
        return Err(Refusal::Shape);
    }
    if e.publisher_pubkey != key {
        return Err(Refusal::NotThisKey);
    }
    if !e.listing_id.strip_prefix(APP_PREFIX).is_some_and(|n| !n.is_empty()) {
        return Err(Refusal::NotCommunity);
    }
    if !e.releases[0].publisher_signature.is_empty() {
        return Err(Refusal::AlreadySigned);
    }
    as_built(&e, doc, key)?;
    Ok(e)
}
