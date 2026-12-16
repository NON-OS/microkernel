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

//! What each step of a purchase says first, and which footer it offers.

use crate::wallet::order::fund_ask::awaits_funds;
use crate::wallet::order::intake::{Pending, Step};
use crate::wallet::order::read::Named;
use crate::wallet::order::terms::words::QUOTING;

const OFFERING: &str = "The meter is asking the seller's agent for its sealed offer. Its proof \
     of work runs between other payments, so this can take a minute.";
const ORDERING: &str = "The meter is making the order and checking its deposit address against \
     the chain.";
const FUND: &str = "The order is made. Fund it from the Shield: send exactly the price, in NOX, \
     to its deposit address. If the seller does not deliver, it comes back to you.";
const FUNDED: &str = "The order is funded. The seller delivers next; if they do not, the \
     price comes back to you.";
const ARRIVING: &str = "NOX is already at the deposit address of this order, so funding is not \
     offered again. The order shows funded once the escrow counts it.";
const DELIVERED: &str = "The seller delivered. Check it before the dispute window ends.";
const PAST: &str = "This order is past funding. Its state is in the rows below.";

/// The screen lead sentence, and the action offered beside Close, if any.
pub fn lead(p: &Pending) -> (&'static str, Option<&'static str>) {
    match (&p.step, &p.read) {
        // Said by the name of the wallet in terms::lines (consent.rs), not here.
        (Step::Consent, Ok(Named::Escrow(_))) => (QUOTING, None),
        (Step::Consent, Err(why)) => (why, None),
        (Step::Offering(_), _) => (OFFERING, None),
        (Step::Ordering(..), _) => (ORDERING, None),
        (Step::Fund(_), _) => super::escrow_words::lead(p).unwrap_or_else(|| funded(p)),
        (Step::Consent, Ok(Named::Voucher(_))) => super::words_voucher::consent(p.held),
        (Step::Opening(..) | Step::Confirming(..) | Step::Opened(_) | Step::Kept(_), _) => {
            super::words_voucher::lead(p)
        }
        (Step::Consent, Ok(Named::Work(_))) => super::work::lead(&p.step),
        (Step::Buying(..) | Step::BuyConfirming(..) | Step::Bought(_), _) => {
            super::work::lead(&p.step)
        }
        (Step::Failed(why), _) => (why, None),
    }
}

/// A made order with nothing else to offer: funding while it waits for its
/// funds, else the state the chain shows.
fn funded(p: &Pending) -> (&'static str, Option<&'static str>) {
    let status = p.watch.status.as_ref();
    if awaits_funds(status) {
        return (FUND, Some("Fund from the Shield"));
    }
    match status.map(|s| s.state) {
        Some(0) => (ARRIVING, None),
        Some(1) => (FUNDED, None),
        Some(2) => (DELIVERED, None),
        _ => (PAST, None),
    }
}

/// Whether the person may close the screen: not while a job runs, nor
/// while a mined opening still waits for the meter to record it.
pub fn closable(p: &Pending) -> bool {
    use crate::wallet::order::send_step::SendStep::{Broadcasting, Signing};
    let sending = p.escrow.as_ref().is_some_and(|e| matches!(e.step, Signing(_) | Broadcasting(_)));
    !sending
        && !matches!(
            p.step,
            Step::Offering(_)
                | Step::Ordering(..)
                | Step::Opening(..)
                | Step::Confirming(..)
                | Step::Buying(..)
                | Step::BuyConfirming(..)
        )
}
