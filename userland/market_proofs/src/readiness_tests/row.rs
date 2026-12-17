// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The row of `OP_INSTALL_READY` over every input it can be given: the
//! verdict is ready only when every one of the eleven gates it writes
//! passes and no jury withdrew the release; each gate sits where `GATES`
//! names it; and the verdict agrees with the one the listing shows.

use nonos_market_proto::{BondCode, GATES, READINESS_LEN};
use nonos_marketplace_abi::InstallReadiness;

use super::fixture::release;
use crate::abi_v3::fixtures::sold;
use crate::chain_hosts::Host;
use crate::install_ready::arch::RUNNING_ARCH;
use crate::install_ready::market::{escrow, market_gates, MarketGates};
use crate::install_ready::row::row;
use crate::install_ready::trust::Trust;
use crate::install_ready::{checks::evaluate, ready};

fn bit(n: u32, i: u32) -> bool {
    n >> i & 1 == 1
}

fn every_input() -> impl Iterator<Item = (InstallReadiness, MarketGates, BondCode, bool)> {
    (0u32..1 << 12).flat_map(|n| {
        let base = InstallReadiness {
            install_ready: bit(n, 0),
            index_signature_valid: bit(n, 1),
            package_url_present: bit(n, 2),
            publisher_signature_present: bit(n, 3),
            validation_passed: bit(n, 4),
            arch_match: bit(n, 5),
            attestation_present: bit(n, 6),
        };
        let more = MarketGates {
            commerce: bit(n, 7),
            attest: bit(n, 8),
            policy: bit(n, 9),
            price: bit(n, 10),
        };
        (0..=u8::MAX).filter_map(BondCode::from_byte).map(move |c| (base, more, c, bit(n, 11)))
    })
}

#[test]
fn ready_only_when_every_gate_written_passes() {
    let mut seen = 0;
    for (base, more, code, down) in every_input() {
        let r = row(&base, &more, code, down);
        let gates = &r[1..1 + GATES.len()];
        let all = gates.iter().all(|&g| g == 1);
        assert_eq!(r[0] == 1, base.install_ready && !down && all, "case {seen}, {code:?}");
        assert!(r[..READINESS_LEN - 1].iter().all(|&b| b <= 1), "case {seen}: one byte a flag");
        seen += 1;
    }
    assert_eq!(seen, (1 << 12) * 9, "every flag, every bond code, withdrawn or not");
}

#[test]
fn each_gate_sits_where_gates_names_it() {
    for (base, more, code, down) in every_input() {
        let r = row(&base, &more, code, down);
        let named = [
            (&b"index signature"[..], base.index_signature_valid),
            (b"package present", base.package_url_present),
            (b"publisher signature", base.publisher_signature_present),
            (b"operator validation", base.validation_passed),
            (b"architecture", base.arch_match),
            (b"attestation", base.attestation_present),
            (b"commerce", more.commerce),
            (b"release attest", more.attest),
            (b"guest policy", more.policy),
            (b"price", more.price),
            (b"bond", code.passes()),
        ];
        for (name, pass) in named {
            let at = GATES.iter().position(|g| *g == name).expect("a gate of GATES");
            assert_eq!(r[1 + at], u8::from(pass), "{}", String::from_utf8_lossy(name));
        }
        assert_eq!(r[READINESS_LEN - 1], code as u8);
    }
}

#[test]
fn the_verdict_agrees_with_the_one_the_listing_shows() {
    let mut e = sold().entries[0].clone();
    (e.listing_id, e.commerce) = ("nonos.app.pkg".into(), None);
    let rel = release(RUNNING_ARCH, 9);
    e.releases = vec![rel.clone()];
    let mut readies = 0;
    let mut pending = rel.clone();
    pending.validation.status = nonos_marketplace_abi::ValidationStatus::Pending;
    for (signed, publisher, rel) in
        [(true, true, &rel), (false, true, &rel), (true, false, &rel), (true, true, &pending)]
    {
        let base =
            evaluate(Trust::signed(signed, rel), &e.listing_id, rel, publisher, escrow(&e), false);
        let more = market_gates(&Host, &e, rel, publisher);
        let shown = ready(Trust::signed(signed, rel), &e, rel, publisher, false);
        readies += usize::from(shown);
        assert_eq!(row(&base, &more, BondCode::NotNeeded, false)[0] == 1, shown);
        assert_eq!(row(&base, &more, BondCode::Active, true)[0], 0, "withdrawn");
    }
    assert_eq!(readies, 1, "only the signed, validated release is ready");
}
