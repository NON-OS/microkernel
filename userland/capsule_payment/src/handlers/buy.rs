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
//! BUY (op 22), from the wallet, in two calls:
//!
//! - START is a job (channel_ops): the meter checks its gas, encodes
//!   approve(settlement, price) and buy(listingId) itself, signs both with
//!   its own key and has settle broadcast them; JOB then answers
//!   approveTx | buyTx.
//! - CONFIRM: by buyTx, the meter answers the order id only for a
//!   Purchased it asked for (`nonos_nox_meter::buy::bought`): its own
//!   address as buyer, the listing and price requested, paid outright.
//!   The order is kept for OWNED before it is answered.
//!   EAGAIN while unmined; sent again, it answers the same.

use alloc::vec::Vec;

use nonos_nox_meter::buy::{bought, Owned};
use nonos_nox_meter::flow::Work as Job;
use nonos_payment_proto::{parse_buy, BuyConfirm, EINVAL};

use super::channel_ops::open_start;
use crate::clients::purchased;
use crate::jobs::Work;
use crate::meter::Meter;
use crate::orders::keep_bought;
use crate::server::{status_of, Call};

pub fn buy(meter: &mut Meter, work: &mut Work, req: &Call<'_>) -> Vec<u8> {
    match parse_buy(req.body) {
        Some(Ok(s)) => open_start(meter, work, Job::Buy(s), req),
        Some(Err(c)) => req.result(confirm(meter, &c)),
        None => req.answer(EINVAL, &[]),
    }
}

fn confirm(meter: &mut Meter, c: &BuyConfirm) -> Result<Vec<u8>, i32> {
    let keys = meter.ready()?;
    let ev = purchased(c.start.chain_id, &c.buy_tx)?;
    let b = bought(&c.start, &keys.address, &ev).map_err(status_of)?;
    let (chain_id, listing_id, order_id) = (c.start.chain_id, b.listing_id, b.order_id);
    keep_bought(Owned { chain_id, listing_id, order_id })?;
    Ok(order_id.to_vec())
}
