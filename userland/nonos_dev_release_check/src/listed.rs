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
//! What another machine checks of a release of an app built with
//! The release of a listing published on another machine, read from the
//! sealed one-entry index `nonos dev publish` wrote there (nonos_dev_listing
//! seal.rs) and `nonos dev import` handed the market here. As the market
//! loads it (capsule_market, ingest/load/local.rs): one entry, named
//! `community.NAME`, whose publisher key is the operator key of the index,
//! no release claiming the operator validated it; and here both signatures
//! must verify under that key, the index and the one release. Anything
//! else is no listing, and nothing is checked against it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_ed25519::{verify, Signature};
use nonos_marketplace_abi::{decode_index, release_signing_bytes, ValidationStatus};

use crate::release::Release;

/// The fields of the one release, owned, as `Release` borrows them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Listed {
    pub package_hash: [u8; 32],
    pub zk_trailer_hash: [u8; 32],
    pub proof_anchors: Vec<[u8; 32]>,
    pub capabilities: Vec<String>,
    pub publisher: [u8; 32],
}

impl Listed {
    pub fn release(&self) -> Release<'_> {
        Release {
            package_hash: self.package_hash,
            zk_trailer_hash: self.zk_trailer_hash,
            proof_anchors: &self.proof_anchors,
            capabilities: &self.capabilities,
            publisher: self.publisher,
        }
    }
}

fn signed(key: &[u8; 32], bytes: &[u8], signature: &[u8]) -> bool {
    let Ok(sig) = <[u8; 64]>::try_from(signature) else { return false };
    verify(key, bytes, &Signature::from_bytes(&sig))
}

/// The release the index `blob` lists for app `name`, or None.
pub fn listed(blob: &[u8], name: &str) -> Option<Listed> {
    let decoded = decode_index(blob).ok()?;
    let index = &decoded.index;
    let [entry] = index.entries.as_slice() else { return None };
    let [r] = entry.releases.as_slice() else { return None };
    let key = entry.publisher_pubkey;
    let shape = entry.listing_id == format!("community.{name}")
        && key == index.operator_pubkey
        && r.validation.status != ValidationStatus::Validated;
    let sealed = shape
        && signed(&key, decoded.signed_bytes, &index.index_signature)
        && signed(&key, &release_signing_bytes(r), &r.publisher_signature);
    sealed.then(|| Listed {
        package_hash: r.package_hash,
        zk_trailer_hash: r.zk_trailer_hash,
        proof_anchors: r.ext.as_ref().map_or_else(Vec::new, |x| x.proof_anchors.clone()),
        capabilities: r.required_capabilities.clone(),
        publisher: key,
    })
}
