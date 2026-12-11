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

use nonos_nox_config::Contract;
use nonos_settle_proto::*;
use sha3::{Digest, Keccak256};

fn selector(signature: &str) -> u32 {
    let h = Keccak256::digest(signature.as_bytes());
    u32::from_be_bytes([h[0], h[1], h[2], h[3]])
}

fn params(signature: &str) -> usize {
    let inner = &signature[signature.find('(').unwrap() + 1..signature.len() - 1];
    inner.split(',').filter(|p| !p.is_empty()).count()
}

#[test]
fn every_view_selector_is_its_signatures_and_ids_are_unique() {
    for (i, v) in VIEWS.iter().enumerate() {
        assert_eq!(v.selector, selector(v.signature).to_be_bytes(), "{}", v.signature);
        assert_eq!(v.args.len(), params(v.signature), "{}", v.signature);
        assert!(VIEWS[..i].iter().all(|w| w.id != v.id), "view {} twice", v.id);
        assert_eq!(view(v.id), Some(v));
    }
    assert_eq!(view(60).unwrap().contract, Contract::ShieldPool);
    assert_eq!(view(14).unwrap().signature, "openNonce(address)");
    assert_eq!(view(61).unwrap().contract, Contract::ShieldPool);
    assert_eq!(view(75).unwrap().contract, Contract::AmountPolicy);
    assert_eq!(view(80).unwrap().contract, Contract::Settlement, "the work listing");
    assert_eq!(view(81).unwrap().contract, Contract::PublisherBond, "the work machine");
    assert_eq!(view(82).unwrap().contract, Contract::Settlement, "the work order");
    assert_eq!(view(90).unwrap().contract, Contract::ReleaseRegistry, "a release rebuilt");
    assert_eq!(view(91).unwrap().contract, Contract::ReleaseRegistry, "its claim");
    for (epoch, share, contract) in [(83, 84, Contract::Settlement), (85, 86, Contract::Escrow)] {
        let epoch = view(epoch).unwrap();
        let share = view(share).unwrap();
        assert_eq!((epoch.contract, epoch.signature), (contract, "epoch_now()"));
        assert_eq!(
            (share.contract, share.signature),
            (contract, "pool_share(uint8,uint256,address)")
        );
    }
    assert_eq!(view(5).unwrap().contract, Contract::NoxToken, "the final token's version");
    assert_eq!(view(87).unwrap().signature, "machineIdOf(bytes32)", "the id of a key now");
    assert_eq!(view(87).unwrap().contract, Contract::PublisherBond);
    assert_eq!(view(88).unwrap().contract, Contract::TpmChallenge, "the open challenge");
    for id in [0, 4, 6, 17, 19, 28, 34, 36, 38, 42, 51, 52, 62, 69, 76, 89, 0xffff] {
        assert_eq!(view(id), None, "{id}");
    }
    assert!(
        VIEWS.iter().all(|v| v.signature != "isBlacklisted(address)"),
        "the final token has none"
    );
}

#[test]
fn every_kind_selector_is_its_signatures_and_kinds_run_1_to_32() {
    for (i, k) in KINDS.iter().enumerate() {
        assert_eq!(k.id as usize, i + 1);
        for (sig, sel) in k.calls {
            let full = sig.replace("(T", &format!("({ORDER_TERMS_TUPLE}"));
            let full = full.replace("(V[]", &format!("({VOUCHER_TUPLE}[]"));
            let full = full.replace("(L,", &format!("({LISTING_TUPLE},"));
            let full = full.replace("(G,", &format!("({REGISTRATION_TUPLE},"));
            let full = full.replace("M,", &format!("{STATEMENT_TUPLE},"));
            let full = full.replace("P,", &format!("{POSTURE_TUPLE},"));
            assert_eq!(*sel, selector(&full), "{sig}");
        }
    }
    assert_eq!(KINDS[0].contract, Contract::NoxToken);
    assert_eq!(KINDS[12].calls[0].1, 0x631969a5, "the meter's open");
    assert_eq!(KINDS[19].contract, Contract::ShieldPool, "ShieldClaim");
    let credit: Vec<_> = KINDS[16..19].iter().map(|k| (k.calls[0].1, k.contract)).collect();
    let owners = [
        (0x1233f45e, Contract::Settlement),
        (0x6c8cc9d9, Contract::Escrow),
        (0x6c8cc9d9, Contract::PublisherBond),
    ];
    assert_eq!(credit, owners, "the settlement's withdraw_credit, the others' withdrawCredit");
    assert_eq!(KINDS[28].contract, Contract::Jury, "the work jury");
    assert_eq!(KINDS[29].contract, Contract::ReleaseRegistry, "the jury's first client");
    assert_eq!(KINDS[30].contract, Contract::ProofBounty, "the jury's second client");
    assert_eq!(KINDS[31].contract, Contract::TpmChallenge, "the third client of the jury");
}

#[test]
fn the_voucher_tuple_is_the_configs_voucher_type() {
    let t = nonos_nox_config::VOUCHER.type_string;
    let fields = &t[t.find('(').unwrap() + 1..t.len() - 1];
    let types: Vec<&str> = fields.split(',').map(|f| f.split(' ').next().unwrap()).collect();
    assert_eq!(format!("({})", types.join(",")), VOUCHER_TUPLE);
    assert_eq!(ORDER_TERMS_TUPLE.matches(',').count(), 13, "14 OrderTerms fields");
}
