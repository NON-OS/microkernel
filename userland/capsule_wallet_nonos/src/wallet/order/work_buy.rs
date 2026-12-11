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
 * Buy on a work sale: once the focus guard armed it, BUY START runs as a
 * meter job (approve, then buy, each signed by the meter);
 * work_bought.rs follows it until the purchase is mined and kept.
 */

use alloc::boxed::Box;

use nonos_payment_proto::{EBUSY, EGAS, ENFILE, ENOPERSIST, EPROTO, OP_BUY};

use super::intake::{Pending, Step};
use super::read::Named;
use super::work::WorkBuy;
use crate::wallet::meter::call::start;

pub(super) fn refused(status: i32) -> &'static str {
    match status {
        EGAS => "The meter's ETH is short of gas, or the fees are above its caps.",
        EBUSY => "The meter is busy with another job; try again soon.",
        ENOPERSIST => "The meter has no disk to keep the purchase on.",
        ENFILE => "The meter keeps no more purchases; this one is paid but not kept.",
        EPROTO => "The chain recorded another purchase than the one asked for.",
        _ => "The meter could not buy it.",
    }
}

/// The work sale Buy acts on, at consent.
pub fn buyable_work(p: &Pending) -> Option<&WorkBuy> {
    let (Step::Consent, Ok(Named::Work(w))) = (&p.step, &p.read) else { return None };
    Some(w)
}

/// BUY START for the sale at consent; the step it leads to.
pub fn buy_work(p: &mut Pending) -> Option<()> {
    let s = buyable_work(p)?.start();
    p.step = match start(OP_BUY, &s.encode()) {
        Ok(id) => Step::Buying(id, Box::new(s)),
        Err(e) => Step::Failed(refused(e)),
    };
    Some(())
}
