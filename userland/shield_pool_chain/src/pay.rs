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

//! A `Pay` log: one public payment queued.

use shielded_pool_core::scan::{Event, Paid};

use crate::calldata::{address_of, bytes_at, word_at};
use crate::{Log, Refused, PAY_TOPIC};

/// The one length of a payment ciphertext (X-Wing), as the pool requires.
const PAYMENT: usize = 1186;
/// The data words: the commitment, the asset, then the payment.
const PAYMENT_AT: usize = 2;

/// The queued payment of a `Pay` log: its queue index, the commitment the
/// pool computed, the asset and the ciphertext.
pub fn paid(log: &Log) -> Result<Event, Refused> {
    let index = log.index_of(PAY_TOPIC)?;
    let cm = word_at(&log.data, 0).ok_or(Refused::Malformed)?;
    let asset = word_at(&log.data, 1).and_then(|w| address_of(&w)).ok_or(Refused::Malformed)?;
    let payment = bytes_at(&log.data, PAYMENT_AT).ok_or(Refused::Malformed)?;
    if payment.len() != PAYMENT {
        return Err(Refused::Malformed);
    }
    Ok(Event::Paid(Paid { index, cm, asset, payment: payment.to_vec() }))
}
