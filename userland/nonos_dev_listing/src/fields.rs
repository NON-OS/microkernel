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
//! are BLAKE3-256 of the program and of the manifest file; its proof
//! anchors are the recipe digest (0) and BLAKE3-256 of the start tag (1);
//! it has no trailer, since no prover has measured it, and it is free.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_dev::{Manifest, WORDS};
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
    pub package_path: &'a str,
    pub publisher_name: &'a str,
    pub description: &'a str,
}

/// The manifest required bits in its own words, in the order the table
/// lists them.
pub fn capabilities(required: u64) -> Vec<String> {
    let held = |bits: u64| bits != 0 && required & bits == bits;
    WORDS.iter().filter(|(_, b)| held(*b)).map(|(w, _)| String::from(*w)).collect()
}

/// The release, its signature still empty.
pub fn release(b: &Built<'_>) -> CapsuleRelease {
    let package_hash = *blake3::hash(b.program).as_bytes();
    let hex: String = package_hash[..8].iter().map(|x| format!("{x:02x}")).collect();
    CapsuleRelease {
        release_id: format!("{}-{hex}", b.manifest.name),
        manifest_hash: *blake3::hash(b.manifest_bytes).as_bytes(),
        package_hash,
        package_url: format!("local:{}", b.package_path),
        publisher_signature: Vec::new(),
        supported_arches: vec![String::from(ARCH)],
        kernel_abi_min: 1,
        required_capabilities: capabilities(b.manifest.required),
        zk_trailer_hash: [0; 32],
        ext: Some(ReleaseExt {
            commerce_hash: *blake3::hash(&commerce_hash_input(&free())).as_bytes(),
            guest_policy: Vec::new(),
            chunk_root: [0; 32],
            content_len: 0,
            proof_anchors: vec![b.recipe, *blake3::hash(b.tag).as_bytes()],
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

/// The entry that carries `release`, under the developer key `publisher`.
pub fn entry(b: &Built<'_>, publisher: [u8; 32], release: CapsuleRelease) -> MarketplaceEntry {
    MarketplaceEntry {
        listing_id: format!("{APP_PREFIX}{}", b.manifest.name),
        capsule_id: release.package_hash,
        name: b.manifest.name.clone(),
        publisher_name: String::from(b.publisher_name),
        publisher_pubkey: publisher,
        publisher_eth_address: [0; 20],
        description: String::from(b.description),
        logo_hash: [0; 32],
        price: PriceModel { kind: PriceKind::Free, amount_atomic: 0, period_seconds: 0 },
        token: TokenInfo {
            symbol: String::from("NOX"),
            decimals: 18,
            chain_id: 1,
            contract_address: Vec::new(),
        },
        commerce: Some(free()),
        releases: vec![release],
    }
}
