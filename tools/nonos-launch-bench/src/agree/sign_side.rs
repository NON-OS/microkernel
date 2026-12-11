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

//! The chain through nonos-sign/src/verify, the verifier of the offline
//! tools and verify.nonos.software, requiring the algorithms the kernel
//! production policy requires.

use nonos_capsule_sign::algs::AlgId;
use nonos_capsule_sign::verify::decode::{
    decode_cert, decode_manifest, decode_trust_anchor_policy,
};
use nonos_capsule_sign::verify::{verify_cert, verify_manifest};

use crate::security::nonos_id_cert::NONOS_PRODUCTION_POLICY;

use super::chain::Chain;
use super::rule::{of_sign, Rule};

/// The kernel production policy in nonos-sign terms.
pub fn required() -> Vec<AlgId> {
    let each = NONOS_PRODUCTION_POLICY.required.iter();
    each.map(|a| AlgId::from_u8(a.as_u8()).expect("an algorithm nonos-sign knows")).collect()
}

pub fn run(chain: &Chain, now_ms: Option<u64>) -> Result<(), Rule> {
    run_with(chain, now_ms, &required())
}

pub fn run_with(chain: &Chain, now_ms: Option<u64>, algs: &[AlgId]) -> Result<(), Rule> {
    let policy = decode_trust_anchor_policy(&chain.policy).map_err(of_sign)?;
    let cert = decode_cert(&chain.cert).map_err(of_sign)?;
    verify_cert(&cert, &chain.cert, &policy, algs, now_ms).map_err(of_sign)?;
    let Some(bytes) = chain.manifest.as_deref() else { return Ok(()) };
    let manifest = decode_manifest(bytes).map_err(of_sign)?;
    verify_manifest(&manifest, bytes, &cert, &chain.cert, &policy, algs).map_err(of_sign)
}
