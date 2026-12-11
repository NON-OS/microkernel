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
/*
 * A work purchase followed: The job of BUY START answers the approve and buy
 * transactions; CONFIRM is then asked every CONFIRM_MS until the buy is
 * mined and the meter keeps the order. The store installs once the
 * market reads that order from the chain.
 */

use alloc::boxed::Box;

use nonos_libc::mk_uptime_ms;
use nonos_payment_proto::{BuyConfirm, EAGAIN};

use super::intake::Step;
use super::work_buy::refused;
use crate::wallet::meter::order_calls::{buy_confirm, order_job};
use crate::wallet::state::State;

const CONFIRM_MS: u64 = 5_000;

/// Whether the purchase moved on.
pub fn poll(state: &mut State) -> bool {
    let Some(p) = state.meter.purchase.as_deref_mut() else { return false };
    p.step = match &p.step {
        Step::Buying(id, s) => match order_job(*id) {
            Err(EAGAIN) => return false,
            Ok(b) if b.len() == 64 => {
                let buy_tx = b[32..].try_into().unwrap_or([0; 32]);
                Step::BuyConfirming(Box::new(BuyConfirm { start: **s, buy_tx }), 0)
            }
            Ok(_) => Step::Failed(refused(0)),
            Err(e) => Step::Failed(refused(e)),
        },
        Step::BuyConfirming(c, at) => {
            let now = mk_uptime_ms().max(0) as u64;
            if now < *at {
                return false;
            }
            match buy_confirm(&c.encode()) {
                Err(EAGAIN) => Step::BuyConfirming(c.clone(), now + CONFIRM_MS),
                Ok(b) if b.len() == 32 => Step::Bought(b[..].try_into().unwrap_or([0; 32])),
                Ok(_) => Step::Failed(refused(0)),
                Err(e) => Step::Failed(refused(e)),
            }
        }
        _ => return false,
    };
    true
}
