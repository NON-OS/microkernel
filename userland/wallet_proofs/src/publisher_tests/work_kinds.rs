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

//! The kinds a work listing may be: 1 app, 2 skill pack, 3 model pack and
//! 4 service, each listed as itself; no kind outside them is listed.

use nonos_marketplace_abi::SettleMode;

use super::fixture::{entry, K, ME};
use crate::intent::{list_of, Behind, Why};

const SETTLEMENT: [u8; 20] = [0xe7; 20];

fn behind() -> Behind {
    Behind {
        machine_id: [0x44; 32],
        release: [0x55; 32],
        attestation: 2,
        content_hash: [0x11; 32],
        claim_hash: [0; 32],
        stake: 100,
        salt: [0x33; 32],
    }
}

#[test]
fn an_app_each_pack_and_a_service_list_as_themselves() {
    let e = entry(SettleMode::Escrow);
    for kind in 1..=4 {
        let (l, _) = list_of(&K, &e, &ME, kind, &behind(), 31_337, &SETTLEMENT).unwrap();
        assert_eq!(l.kind, kind);
    }
}

#[test]
fn no_kind_outside_them_is_listed() {
    let e = entry(SettleMode::Escrow);
    for kind in [0, 5, 6, 255] {
        let refused = list_of(&K, &e, &ME, kind, &behind(), 31_337, &SETTLEMENT).map(|_| ());
        assert_eq!(refused, Err(Why::Unpriced), "kind {kind}");
    }
}
