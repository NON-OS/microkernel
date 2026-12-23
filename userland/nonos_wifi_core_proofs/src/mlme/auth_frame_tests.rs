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
//! Naming the machine's audio when it cannot play.
//! The authentication frames a join takes and sends: Open System answers
//! only with transaction 2, and every SAE frame the station sends, its
//! confirm as much as its commit, names algorithm 3.

use crate::ap_sim::AP_RSNE_MIXED;
use crate::mlme::frames::{mgmt, open_auth_ok, sae_from_ap};
use crate::mlme::sim::{beacon, join, rsne, AP, PASS, STA};
use nonos_wifi_core::dot11::header::MAC_HEADER_LEN;
use nonos_wifi_core::rsn::JoinPolicy;
use nonos_wifi_core::sae::hnp::derive_pwe;
use nonos_wifi_core::sae::{SaeStation, SaeStep};

#[test]
fn open_system_answers_only_with_transaction_two() {
    let mut m = join(JoinPolicy::ANY);
    m.on_mgmt(&beacon(AP, &[&rsne(&[2], 0, 4)])).tx.expect("open authentication");
    let echo = mgmt(11, AP, STA, &[0, 0, 1, 0, 0, 0]);
    assert!(m.on_mgmt(&echo).tx.is_none(), "transaction 1 taken as the answer");
    assert!(m.on_mgmt(&open_auth_ok(AP, STA)).tx.is_some(), "the answer, then association");
}

#[test]
fn the_sae_confirm_names_algorithm_sae() {
    let mut m = join(JoinPolicy::ANY);
    let commit = m.on_mgmt(&beacon(AP, &[&AP_RSNE_MIXED])).tx.expect("an SAE commit");
    let pwe = derive_pwe(PASS, &vec![9u8; PASS.len()], &AP, &STA).unwrap();
    let mut ap = SaeStation::start(pwe, false, &[0x33; 32], &[0x44; 32]).unwrap();
    let body = &commit[MAC_HEADER_LEN..];
    let SaeStep::Send { .. } = ap.on_frame(1, 0, &body[6..]) else { panic!("the AP takes it") };
    let (_, status, ap_commit) = ap.commit_frame();
    let confirm = m.on_mgmt(&sae_from_ap(1, status, &ap_commit)).tx.expect("the confirm");
    let cb = &confirm[MAC_HEADER_LEN..];
    assert_eq!((u16::from_le_bytes([cb[0], cb[1]]), cb[2]), (3, 2), "algorithm 3, transaction 2");
}
