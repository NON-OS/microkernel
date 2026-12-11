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

//! A `Pay` log and the `pay` call that made it: one public payment queued.

use shielded_pool_core::scan::{Event, Paid};
use stark8::keccak::keccak256;

use crate::calldata::{address_of, args_of, bytes_at, word_at};
use crate::{Log, Refused, PAY_TOPIC};

/// `pay` without and with a permit. The asset is head word 0 and the
/// payment the dynamic argument of head word 6 in both; the permit, a
/// static tuple, follows the head.
const PAY: [&str; 2] = [
    "pay(address,uint256,uint256[4],bytes)",
    "pay(address,uint256,uint256[4],bytes,(uint256,uint8,bytes32,bytes32))",
];
const PAYMENT_AT: usize = 6;

/// The queued payment of `log` and the input of the call that emitted it.
pub fn paid(log: &Log, input: &[u8]) -> Result<Event, Refused> {
    let (index, data) = log.read(PAY_TOPIC, 2)?;
    let args = args_of(input, &PAY).ok_or(Refused::NotTheCall)?;
    let asset = word_at(args, 0).and_then(|w| address_of(&w)).ok_or(Refused::Malformed)?;
    let payment = bytes_at(args, PAYMENT_AT).ok_or(Refused::Malformed)?;
    if keccak256(payment) != data[1] {
        return Err(Refused::HashDiffers);
    }
    Ok(Event::Paid(Paid { index, cm: data[0], asset, payment: payment.to_vec() }))
}
