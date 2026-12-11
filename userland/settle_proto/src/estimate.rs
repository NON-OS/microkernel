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

//! Gas estimates and known refusals for publisher credit withdrawals.

use crate::{EINVAL, WITHDRAW_FEE_CHARGED, WITHDRAW_NO_CREDIT};
use nonos_eth_rpc::{object_for_id, parse_u64, rpc_error, RpcError};

const ESTIMATE_ID: u64 = 2;

/// Whether the intent withdraws creator credit from settlement or escrow.
pub fn is_credit_withdrawal(kind: u8) -> bool {
    matches!(kind, 17 | 18)
}

/// Read the estimate reply. Known withdrawal reverts have stable refusal
/// codes. A missing, malformed or unrecognized estimate returns EINVAL.
pub fn intent_estimate(kind: u8, reply: &[u8]) -> Result<u64, i32> {
    let object = object_for_id(reply, ESTIMATE_ID).ok_or(EINVAL)?;
    if !is_credit_withdrawal(kind) {
        return parse_u64(object).ok_or(EINVAL);
    }
    match rpc_error(object) {
        Some(RpcError::Message(message)) => Err(withdrawal_refusal(message)),
        Some(RpcError::Unnamed) => Err(EINVAL),
        None => parse_u64(object).ok_or(EINVAL),
    }
}

fn withdrawal_refusal(message: &[u8]) -> i32 {
    let reason = message.strip_prefix(b"execution reverted: ").unwrap_or(message);
    match reason {
        b"nothing to withdraw" => WITHDRAW_NO_CREDIT,
        b"fee charged" => WITHDRAW_FEE_CHARGED,
        _ => EINVAL,
    }
}
