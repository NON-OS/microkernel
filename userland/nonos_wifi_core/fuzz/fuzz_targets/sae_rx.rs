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

//! Any run of authentication frames given to a station in the middle of a
//! WPA3 (SAE) exchange: the access point's own commit and confirm, a confirm
//! with one byte changed, token requests and anything else, as the input
//! picks. Nothing panics. The exchange is accepted on the access point's own
//! confirm only, then with the key that side holds; the station sends at most three commits with a token and three confirms, and
//! an accepted exchange takes no further frame.

#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use nonos_p256::ProjectivePoint;
use nonos_wifi_core::sae::frame::{SEQ_COMMIT, SEQ_CONFIRM, STATUS_ANTI_CLOGGING_TOKEN_REQ};
use nonos_wifi_core::sae::hnp::derive_pwe;
use nonos_wifi_core::sae::station::{CONFIRMS_MAX, TOKENS_MAX};
use nonos_wifi_core::sae::{SaeState, SaeStation, SaeStep};

/// The extension element a token travels in under hash-to-element, and its id.
const EXTENSION: u8 = 255;
const EXT_TOKEN: u8 = 93;

/// Frames in one input: more than every bound of the exchange together.
const FRAMES: usize = 16;

fn start(h2e: bool, rand: u8) -> SaeStation {
    static PWE: OnceLock<ProjectivePoint> = OnceLock::new();
    let pwe = PWE.get_or_init(|| {
        derive_pwe(b"pw", b"pw", &[2, 0, 0, 0, 0, 1], &[2, 0, 0, 0, 0, 2]).unwrap()
    });
    SaeStation::start(*pwe, h2e, &[rand; 32], &[rand + 1; 32]).unwrap()
}

fn sent(step: SaeStep) -> Vec<u8> {
    let SaeStep::Send { body, .. } = step else { panic!("no answer to a genuine frame") };
    body
}

/// What the access point sends in an exchange with no one in between.
struct Genuine {
    status: u16,
    commit: Vec<u8>,
    confirm: Vec<u8>,
    pmk: [u8; 32],
}

fn genuine(h2e: bool) -> Genuine {
    let (mut sta, mut ap) = (start(h2e, 0x11), start(h2e, 0x33));
    let ((_, status, commit), (_, _, heard)) = (ap.commit_frame(), sta.commit_frame());
    let confirm = sent(ap.on_frame(SEQ_COMMIT, status, &heard));
    let answer = sent(sta.on_frame(SEQ_COMMIT, status, &commit));
    let SaeStep::Accepted { pmk } = ap.on_frame(SEQ_CONFIRM, 0, &answer) else {
        panic!("the confirm of the station refused")
    };
    Genuine { status, commit, confirm, pmk }
}

fuzz_target!(|data: &[u8]| {
    static PEERS: OnceLock<[Genuine; 2]> = OnceLock::new();
    let Some((&mode, mut rest)) = data.split_first() else { return };
    let h2e = mode & 1 != 0;
    let ap = &PEERS.get_or_init(|| [genuine(false), genuine(true)])[usize::from(h2e)];
    let mut sta = start(h2e, 0x11);
    let (mut commits, mut confirms) = (0, 0);
    for _ in 0..FRAMES {
        let Some((&[what, seq, status, len], tail)) = rest.split_first_chunk::<4>() else { break };
        let (body, next) = tail.split_at(usize::from(len).min(tail.len()));
        rest = next;
        let before = sta.state();
        let (seq, status, body) = match what % 6 {
            0 => (SEQ_COMMIT, ap.status, ap.commit.clone()),
            1 => (SEQ_CONFIRM, 0, ap.confirm.clone()),
            2 => {
                let mut forged = ap.confirm.clone();
                forged[2 + usize::from(seq) % 32] ^= status.max(1);
                (SEQ_CONFIRM, 0, forged)
            }
            // A token request of group 19, plain or in its container.
            3 => (SEQ_COMMIT, STATUS_ANTI_CLOGGING_TOKEN_REQ, [&[19, 0], body].concat()),
            4 => {
                let held = [&[19, 0, EXTENSION, seq, EXT_TOKEN], body];
                (SEQ_COMMIT, STATUS_ANTI_CLOGGING_TOKEN_REQ, held.concat())
            }
            _ => (u16::from(seq), u16::from(status), body.to_vec()),
        };
        match sta.on_frame(seq, status, &body) {
            SaeStep::Accepted { pmk } => {
                assert!(body.starts_with(&ap.confirm), "accepted on another confirm");
                assert!(before == SaeState::Confirmed && pmk == ap.pmk);
            }
            SaeStep::Send { seq: SEQ_COMMIT, .. } => commits += 1,
            SaeStep::Send { .. } => confirms += 1,
            SaeStep::Ignore => {}
        }
        let done = sta.state() == SaeState::Accepted;
        assert!(done || before != SaeState::Accepted, "an accepted exchange undone");
        assert!(!done || sta.failure().is_none());
        assert_eq!(sta.pmk().is_some(), done);
        assert!(commits <= TOKENS_MAX && confirms <= CONFIRMS_MAX, "answers without a bound");
    }
});
