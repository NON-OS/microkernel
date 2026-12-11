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

//! The market of NoxWorkSettlement logs: listings, closed orders, bounties and
//! fees (abi/NOX_WORK_V1.md section 7). Purchased has its own reader,
//! crate::Purchased, which the OS receipts already use.

use super::topics::*;
use super::{addr, bytes32, u64_of, u8_of, uint, word, words, Record};

pub(super) fn read(topics: &[[u8; 32]], data: &[u8]) -> Option<Record> {
    let w = |i| word(data, i);
    let words = |n: usize| words(data, n);
    match topics {
        [t, listing_id, machine_id] if *t == LISTED_TOPIC && words(4) => Some(Record::Listed {
            listing_id: *listing_id,
            machine_id: *machine_id,
            kind: u8_of(w(0)?)?,
            price_model: u8_of(w(1)?)?,
            price: uint(w(2)?, 16)?,
            payout: addr(w(3)?)?,
        }),
        [t, listing_id] if *t == DELISTED_TOPIC && words(0) => {
            Some(Record::Delisted { listing_id: *listing_id })
        }
        [t, order_id] if *t == ORDER_CLOSED_TOPIC && words(1) => {
            Some(Record::OrderClosed { order_id: *order_id, outcome: u8_of(w(0)?)? })
        }
        [t, bounty_id, poster] if *t == BOUNTY_POSTED_TOPIC && words(3) => {
            Some(Record::BountyPosted {
                bounty_id: *bounty_id,
                poster: addr(poster)?,
                reward: uint(w(0)?, 16)?,
                claim_end: u64_of(w(1)?)?,
                reveal_end: u64_of(w(2)?)?,
            })
        }
        [t, bounty_id] if *t == BOUNTY_CLOSED_TOPIC && words(2) => Some(Record::BountyClosed {
            bounty_id: *bounty_id,
            outcome: u8_of(w(0)?)?,
            winner: bytes32(w(1)?)?,
        }),
        [t, subject] if *t == FEE_TAKEN_TOPIC && words(2) => Some(Record::FeeTaken {
            subject: *subject,
            fee: uint(w(0)?, 16)?,
            epoch: u64_of(w(1)?)?,
        }),
        _ => None,
    }
}
