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
//! OWNED (op 23), from the market install gate and the store: the order
//! BUY CONFIRM kept for a listing, and the address of the meter, its buyer.
//! ENOENT for a listing this meter did not buy. The caller reads the
//! order itself from the chain.

use alloc::vec::Vec;

use nonos_nox_meter::buy::owned_of;
use nonos_payment_proto::{OwnedAsk, OwnedReply, EINVAL, ENOENT};

use crate::meter::Meter;
use crate::orders::bought;
use crate::server::Call;

pub fn owned(meter: &mut Meter, req: &Call<'_>) -> Vec<u8> {
    let Some(ask) = OwnedAsk::parse(req.body) else {
        return req.answer(EINVAL, &[]);
    };
    req.result(reply(meter, &ask))
}

fn reply(meter: &mut Meter, ask: &OwnedAsk) -> Result<Vec<u8>, i32> {
    let meter = meter.ready()?.address;
    let o = owned_of(&bought()?, ask.chain_id, &ask.listing_id).ok_or(ENOENT)?;
    Ok(OwnedReply { order_id: o.order_id, meter }.encode())
}
