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
//! What the station does with a frame by its sequence number, its status
//! and its own state: an exchange once accepted takes nothing more, an
//! unknown sequence number is ignored, a token is asked for only while
//! committed and must parse, and a rejection is kept as the reason.

use nonos_wifi_core::sae::frame::STATUS_SUCCESS;
use nonos_wifi_core::sae::hnp::derive_pwe;
use nonos_wifi_core::sae::{SaeFailure, SaeState, SaeStation, SaeStep};

const TOKEN_REQ: u16 = 76;
const STA: [u8; 6] = [0x02, 0, 0, 0, 0, 1];
const AP: [u8; 6] = [0x02, 0, 0, 0, 0, 2];

/// The station and the AP, both committed; the AP's commit body.
fn committed() -> (SaeStation, SaeStation, Vec<u8>) {
    let pwe = derive_pwe(b"correct horse", &[7; 13], &STA, &AP).unwrap();
    let sta = SaeStation::start(pwe, false, &[0x11; 32], &[0x22; 32]).unwrap();
    let ap = SaeStation::start(pwe, false, &[0x33; 32], &[0x44; 32]).unwrap();
    let (_, _, ap_commit) = ap.commit_frame();
    (sta, ap, ap_commit)
}

fn token_request() -> Vec<u8> {
    [&[0x13, 0x00][..], &[9; 32]].concat()
}

#[test]
fn an_accepted_exchange_takes_no_token_request_or_rejection() {
    let (mut sta, mut ap, ap_commit) = committed();
    let (_, status, sta_commit) = sta.commit_frame();
    let SaeStep::Send { body: ap_confirm, .. } = ap.on_frame(1, status, &sta_commit) else {
        panic!("the AP confirms");
    };
    assert!(matches!(sta.on_frame(1, STATUS_SUCCESS, &ap_commit), SaeStep::Send { .. }));
    assert!(matches!(sta.on_frame(2, 0, &ap_confirm), SaeStep::Accepted { .. }));
    assert!(matches!(sta.on_frame(1, TOKEN_REQ, &token_request()), SaeStep::Ignore));
    assert!(matches!(sta.on_frame(1, 1, &[]), SaeStep::Ignore));
    assert_eq!((sta.state(), sta.failure()), (SaeState::Accepted, None));
}

#[test]
fn a_commit_under_another_sequence_number_is_ignored() {
    let (mut sta, _, ap_commit) = committed();
    assert!(matches!(sta.on_frame(3, STATUS_SUCCESS, &ap_commit), SaeStep::Ignore));
    assert_eq!(sta.state(), SaeState::Committed);
}

#[test]
fn a_token_is_taken_only_while_committed_and_only_if_it_parses() {
    let (mut sta, _, ap_commit) = committed();
    assert!(matches!(sta.on_frame(1, TOKEN_REQ, &[0x13]), SaeStep::Ignore));
    assert_eq!(sta.failure(), Some(SaeFailure::BadCommit), "a cut token request");
    assert!(matches!(sta.on_frame(1, STATUS_SUCCESS, &ap_commit), SaeStep::Send { .. }));
    assert_eq!(sta.state(), SaeState::Confirmed);
    assert!(matches!(sta.on_frame(1, TOKEN_REQ, &token_request()), SaeStep::Ignore), "confirmed");
    assert_eq!(sta.failure(), Some(SaeFailure::Rejected(TOKEN_REQ)));
}

#[test]
fn a_rejected_commit_keeps_its_status_as_the_reason() {
    let (mut sta, _, _) = committed();
    assert!(matches!(sta.on_frame(1, 1, &[]), SaeStep::Ignore));
    assert_eq!(sta.failure(), Some(SaeFailure::Rejected(1)));
}
