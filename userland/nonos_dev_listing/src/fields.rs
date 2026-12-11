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
//! The entry and its one release for an app built on this machine. The id
//! is `community.` and the name, which puts it under Community; the hashes
//! are BLAKE3-256 of the program and of the manifest file; its trailer
//! hash is BLAKE3-256 of the v5 trailer of nonos_dev_root; its proof anchors
//! are the recipe digest (0), BLAKE3-256 of the start tag (1), the developer
//! root the trailer folds to (2) and BLAKE3-256 of the receipt (3); it is free.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_dev::Manifest;

use super::parts::Parts;
use nonos_marketplace_abi::{
    commerce_hash_input, CapsuleRelease, Commerce, MarketplaceEntry, PriceKind, PriceModel,
    ReleaseExt, SettleMode, TokenInfo, ValidationReport, ValidationStatus,
};

pub const APP_PREFIX: &str = "community.";
pub const ARCH: &str = "x86_64-nonos";

/// What `nonos dev build` left for one app, and what the person said of it.
pub struct Built<'a> {
    pub manifest: &'a Manifest,
    pub manifest_bytes: &'a [u8],
    pub program: &'a [u8],
    pub recipe: [u8; 32],
    /// The start tag `nonos dev build` wrote, which the kernel checks at
    /// every start on this machine.
    pub tag: &'a [u8],
    /// The v5 trailer, developer root (nonos_dev_root) and receipt
    /// (abi/receipt_chain.md) nonos dev build wrote for the program.
    pub trailer: &'a [u8],
    pub root: [u8; 32],
    pub receipt: &'a [u8],
    pub publisher_name: &'a str,
    pub description: &'a str,
}

/// The release, its signature still empty. The package is named by the app
/// folder alone, relative to the home folder, so no other folder name of
/// the person leaves the machine.
pub fn release(p: &Parts) -> CapsuleRelease {
    let hex: String = p.package_hash[..8].iter().map(|x| format!("{x:02x}")).collect();
    CapsuleRelease {
        release_id: format!("{}-{hex}", p.name),
        manifest_hash: p.manifest_hash,
        package_hash: p.package_hash,
        package_url: format!("local:{0}/out/{0}", p.name),
        publisher_signature: Vec::new(),
        supported_arches: vec![String::from(ARCH)],
        kernel_abi_min: 1,
        required_capabilities: p.capabilities.clone(),
        zk_trailer_hash: p.trailer_hash,
        ext: Some(ReleaseExt {
            commerce_hash: *blake3::hash(&commerce_hash_input(&free())).as_bytes(),
            guest_policy: Vec::new(),
            chunk_root: [0; 32],
            content_len: 0,
            proof_anchors: vec![p.recipe, p.tag_hash, p.root, p.receipt_hash],
            release_attest_sig: [0; 65],
        }),
        validation: ValidationReport {
            status: ValidationStatus::Unknown,
            note: String::new(),
            validator_id: String::new(),
            validated_at_ms: 0,
        },
    }
}

/// The commerce block of a free listing: no payee, no bond, nothing owed.
pub fn free() -> Commerce {
    Commerce {
        payee: [0; 20],
        bond_id: [0; 32],
        unit: [0; 32],
        unit_price: 0,
        min_charge: 0,
        settle_mode: SettleMode::Free,
        proof_reqs: Vec::new(),
        binding_sig: [0; 65],
    }
}

/// The entry with its one unsigned release, under the developer key
/// `publisher`.
pub fn entry(p: &Parts, publisher: [u8; 32]) -> MarketplaceEntry {
    MarketplaceEntry {
        listing_id: format!("{APP_PREFIX}{}", p.name),
        capsule_id: p.package_hash,
        name: p.name.clone(),
        publisher_name: p.publisher_name.clone(),
        publisher_pubkey: publisher,
        publisher_eth_address: [0; 20],
        description: p.description.clone(),
        logo_hash: [0; 32],
        price: PriceModel { kind: PriceKind::Free, amount_atomic: 0, period_seconds: 0 },
        token: TokenInfo {
            symbol: String::from("NOX"),
            decimals: 18,
            chain_id: 1,
            contract_address: Vec::new(),
        },
        commerce: Some(free()),
        releases: vec![release(p)],
    }
}
