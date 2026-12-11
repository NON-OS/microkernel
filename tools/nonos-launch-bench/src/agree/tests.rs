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

//! One verdict from both verifiers on every release vector, and a check
//! that a verdict changed on one side alone is seen.

use std::collections::BTreeSet;

use nonos_capsule_sign::algs::AlgId;

use super::chain::{origin, rebuild};
use super::rule::Rule;
use super::{kernel_side, sign_side, vectors};

#[test]
fn both_verifiers_give_each_release_vector_one_verdict() {
    let all = vectors::all();
    assert_eq!(all.len(), 150, "vectors read");
    let mut accepted = 0;
    let mut rules = BTreeSet::new();
    for v in &all {
        let chain = rebuild(v, origin(&all, v));
        for now in [None, chain.valid_from] {
            let kernel = kernel_side::run(&chain, now);
            let sign = sign_side::run(&chain, now);
            assert_eq!(kernel, sign, "{} {} at {now:?}", v.name, v.scheme);
            assert_eq!(kernel.is_ok(), v.expect, "{} {} at {now:?}", v.name, v.scheme);
            accepted += usize::from(kernel.is_ok());
            rules.extend(kernel.err().map(|r| format!("{r:?}")));
        }
    }
    assert_eq!(accepted, 24, "the 12 real signatures, at both instants");
    let want = ["Decode", "PublisherSignature(\"ed25519\")", "TrustAnchorSignature(\"mldsa65\")"];
    for rule in want {
        assert!(rules.contains(rule), "{rule} among {rules:?}");
    }
}

#[test]
fn a_forgery_accepted_by_one_side_only_is_seen() {
    let all = vectors::all();
    let bad_signature = |v: &&vectors::Vector| {
        let real = origin(&all, v);
        v.scheme == "mldsa65" && v.message == real.message && v.signature != real.signature
    };
    let forged = all.iter().find(bad_signature).expect("an ML-DSA-65 signature forgery");
    let real = origin(&all, forged);
    let kernel = kernel_side::run(&rebuild(forged, real), None);
    assert_eq!(kernel, Err(Rule::TrustAnchorSignature("mldsa65")), "{}", forged.name);
    // A side that dropped the ML-DSA-65 check would see the real chain.
    let blind = sign_side::run(&rebuild(real, real), None);
    assert_eq!(blind, Ok(()));
    assert_ne!(kernel, blind);
    // Asked for fewer algorithms than the certificate carries, nonos-sign
    // refuses by policy, not by signature: a changed rule changes the word.
    let fewer = sign_side::run_with(&rebuild(forged, real), None, &[AlgId::Ed25519]);
    assert_eq!(fewer, Err(Rule::TrustAnchorPolicy));
    assert_ne!(kernel, fewer);
}

#[test]
fn each_rule_reads_the_same_from_both_verifiers() {
    use super::rule::{of_kernel_cert, of_sign};
    use crate::security::nonos_id_cert::IdCertVerifyError as C;
    use nonos_capsule_sign::error::SignError as S;
    let pairs = [
        (C::EpochStale, S::VerifyEpochStale),
        (C::Revoked, S::VerifyCertRevoked),
        (C::NonosIdRevoked, S::VerifyNonosIdRevoked),
        (C::Expired, S::VerifyExpired),
        (C::NotYetValid, S::VerifyNotYetValid),
        (C::TrustAnchorPolicy, S::VerifyTrustAnchorPolicy),
    ];
    let mut seen = BTreeSet::new();
    for (c, s) in pairs {
        let rule = of_kernel_cert(c);
        assert_eq!(rule, of_sign(s));
        assert!(seen.insert(format!("{rule:?}")), "{rule:?} names one rule");
    }
    assert_ne!(of_sign(S::VerifyCertRevoked), Rule::NonosIdRevoked);
}
