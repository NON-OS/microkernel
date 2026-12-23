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

//! The older pool on Sepolia: a release has no screen, press, job or row of
//! it, whatever the wallet is asked; a development build has them there and
//! nowhere else.

use nonos_nox_config::SEPOLIA_SHIELD;
use shield_wire::*;
use wallet_screen_proofs::wallet::arm::rows::{ROW_CLAIM, ROW_CLOSE};
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::screen::hits::Press;
use wallet_screen_proofs::wallet::screen::shield::click;
use wallet_screen_proofs::wallet::screen::side::activity_shield;
use wallet_screen_proofs::wallet::shield::due::Why;
use wallet_screen_proofs::wallet::shield::open::{here, open, ELSEWHERE};
use wallet_screen_proofs::wallet::shield::pool_open::serves;
use wallet_screen_proofs::wallet::shield::probe::Shield;
use wallet_screen_proofs::wallet::shield::{job, landed_poll};
use wallet_screen_proofs::wallet::state::side::Side;
use wallet_screen_proofs::wallet::state::{State, VIEW_SHIELD};

use crate::hold_older::meter_takes;
use crate::side_keys::{column, presses};
use crate::side_states::{opened, routed};

/// Its ops, whose jobs the wallet starts.
const JOBS: [u16; 14] = [
    OP_OPEN_WORDS,
    OP_OPEN_KEY,
    OP_SYNC,
    OP_REVIEW_SHIELD,
    OP_REVIEW_SIGNED,
    OP_CONFIRM,
    OP_QUOTE,
    OP_SEND,
    OP_WITHDRAW,
    OP_FOLLOW,
    OP_REVIEW_SELF_SETTLE,
    OP_TAKE_BACK,
    OP_FRESH_ADDRESS,
    OP_SHIELD_FROM_FRESH,
];

/// Notes on Sepolia, as a release draws it.
pub fn notes() -> State {
    let mut s = routed(opened(VIEW_SHIELD));
    (s.side, s.shield) = (Side::Private, Shield::Present);
    s
}

pub fn where_it_is() {
    for (sepolia, there) in [(false, false), (true, SEPOLIA_SHIELD)] {
        chain::pick(sepolia);
        assert_eq!(here(), there);
        for op in JOBS {
            assert_eq!(serves(op), there, "op {op}");
        }
        for op in [OP_POOL_SYNC, OP_POOL_DEPOSIT, OP_POOL_SPEND, OP_POOL_OWED, OP_POOL_CLAIM] {
            assert!(serves(op) != sepolia || there, "op {op}: the depth 26 pool is on mainnet");
        }
    }
    chain::pick(false);
    assert!(meter_takes(ROW_CLOSE), "the meter is drawn and armed");
    assert_eq!(meter_takes(ROW_CLAIM), SEPOLIA_SHIELD);
    if !SEPOLIA_SHIELD {
        nothing_of_it();
    }
}

fn nothing_of_it() {
    chain::pick(true);
    /* Whatever screen was last up, Sepolia shows Notes, which says that this
     * network has no pool, and only the column can be pressed. */
    for screen in 0..=9 {
        let mut s = notes();
        s.shield_ui.screen = screen;
        assert_eq!(presses(&s), column(Side::Private), "screen {screen}");
        for n in 0..4 {
            click::click(&mut s, Press::Footer(n));
        }
        assert!(s.shield_ui.waiting.is_none() && s.acct.address_ready);
    }
    for op in JOBS {
        let mut s = notes();
        assert!(!job::start(&mut s, op, &[]), "op {op}");
        assert_eq!(s.shield_ui.failure.as_deref(), Some(ELSEWHERE), "never asked: op {op}");
    }
    let mut s = notes();
    open(&mut s);
    assert!(!s.shield_ui.opened && s.shield_ui.failure.as_deref() == Some(ELSEWHERE));
    let mut s = crate::activity_states::through_the_shield();
    chain::pick(true);
    assert!(activity_shield::listed(&s).is_empty() && activity_shield::said(&s).is_empty());
    s.meter.landed.scan.start();
    s.meter.landed.due.add([0x71; 20], Why::RefundSent, 0);
    assert!(!landed_poll::poll(&mut s) && s.meter.landed.reading.is_none());
    chain::pick(false);
}
