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

//! A release's attest under review, relied on by the Bond of the local test
//! chain (nonos_nox_config deploy/devnet.rs): no public network has a Bond
//! yet, so the address is test data here and the wallet itself signs none.

use nonos_app_skeleton::PaintBuffer;
use nonos_marketplace_abi::{
    CapsuleRelease, Commerce, MarketplaceEntry, PriceKind, PriceModel, ReleaseExt, SettleMode,
    TokenInfo, ValidationReport, ValidationStatus,
};
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;
use wallet_screen_proofs::wallet::arm::moves::Shown;
use wallet_screen_proofs::wallet::arm::on_show::on_show;
use wallet_screen_proofs::wallet::look::scroll;
use wallet_screen_proofs::wallet::screen::publisher::attest_screen::show_under;
use wallet_screen_proofs::wallet::screen::side::pinned;
use wallet_screen_proofs::wallet::state::{State, VIEW_PUBLISHER};

use crate::armed_states::armed;
use crate::pins::{seen, signs, wheel, LOW};
use crate::shot::Shot;
use crate::side_states::public_home;
use crate::sides::USUAL;

const BOND: [u8; 20] = [
    0xcf, 0x7e, 0xd3, 0xac, 0xca, 0x5a, 0x46, 0x7e, 0x9e, 0x70, 0x4c, 0x70, 0x3e, 0x8d, 0x87, 0xf6,
    0x34, 0xfb, 0x0f, 0xc9,
];

fn release() -> CapsuleRelease {
    CapsuleRelease {
        release_id: "qwen-small@1".into(),
        manifest_hash: [1; 32],
        package_hash: [0x9a; 32],
        package_url: "https://h/p".into(),
        publisher_signature: vec![],
        supported_arches: vec!["x86_64-nonos".into()],
        kernel_abi_min: 1,
        required_capabilities: vec![],
        zk_trailer_hash: [0; 32],
        ext: Some(ReleaseExt {
            commerce_hash: [0xc0; 32],
            guest_policy: vec![],
            chunk_root: [0xcc; 32],
            content_len: 4096,
            proof_anchors: vec![],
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

/// An entry of the open account's. The host answers every keccak with
/// zeros, so its bond id is zeros too.
fn entry(me: [u8; 20]) -> MarketplaceEntry {
    MarketplaceEntry {
        listing_id: "linux.qwen-small".into(),
        capsule_id: [0; 32],
        name: "qwen".into(),
        publisher_name: "p".into(),
        publisher_pubkey: [0x22; 32],
        publisher_eth_address: me,
        description: String::new(),
        logo_hash: [0; 32],
        price: PriceModel { kind: PriceKind::OneTime, amount_atomic: 1_000, period_seconds: 0 },
        token: TokenInfo {
            symbol: "NOX".into(),
            decimals: 18,
            chain_id: 1,
            contract_address: vec![],
        },
        commerce: Some(Commerce {
            payee: me,
            bond_id: [0; 32],
            unit: [0; 32],
            unit_price: 1_000,
            min_charge: 1,
            settle_mode: SettleMode::Escrow,
            proof_reqs: vec![],
            binding_sig: [0; 65],
        }),
        releases: vec![release()],
    }
}

pub fn attest() -> State {
    let mut s = public_home();
    s.view = VIEW_PUBLISHER;
    s.publisher.entry = Some(entry(s.acct.address));
    s.publisher.attest_ask = Some(0);
    s.publisher.attest_digest = Some([0; 32]);
    armed(s)
}

fn draw(state: &State, bond: &[u8; 20], h: u32, steps: u8) -> Shot {
    set_scale(4);
    set_steps(steps);
    let mut px = vec![0u32; (1280 * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: h };
    pinned::begin();
    show_under(state, 0, bond, &mut fb);
    scroll::finish(&mut fb);
    set_steps(USUAL);
    Shot { w: 1280, h, px }
}

/// As pins.rs holds every other review: the Bond that relies on it stands
/// over the button at every Text size, and in a low window nothing signs
/// until it was on the screen, nor after another Bond took its place.
pub fn attest_pins() {
    let mut other = BOND;
    other[9] ^= 1;
    for steps in 0..=7 {
        let mut s = attest();
        assert_eq!(on_show(&s), Some(Shown::AttestReview));
        draw(&s, &BOND, 720, steps);
        for notches in [0, 50] {
            wheel(&mut s, notches);
            let was = draw(&s, &BOND, 720, steps);
            let button = signs("attest").unwrap_or_else(|| panic!("no button at {steps}"));
            assert!(seen(&was, &draw(&s, &other, 720, steps), button), "{steps}: another Bond");
        }
        let mut s = attest();
        draw(&s, &BOND, LOW, steps);
        if !pinned::waits() {
            continue;
        }
        assert!(signs("attest").is_none(), "{steps} signs unseen");
        for _ in 0..80 {
            wheel(&mut s, 1);
            draw(&s, &BOND, LOW, steps);
        }
        assert!(!pinned::waits() && signs("attest").is_some(), "{steps} never signs");
        draw(&s, &other, LOW, steps);
        assert!(pinned::waits() && signs("attest").is_none(), "{steps}: another Bond unseen");
    }
}
