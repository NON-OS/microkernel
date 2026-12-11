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

//! Card text for refused publisher quotes.

use nonos_settle_proto::{is_credit_withdrawal, WITHDRAW_FEE_CHARGED, WITHDRAW_NO_CREDIT};

const NO_QUOTE: &str = "settle did not quote the transaction; try again";

/// Describe a refused quote without forwarding node text. Only creator
/// credit withdrawals recognize withdrawal refusal statuses.
pub(crate) fn quote_refusal(kind: u8, status: i32) -> &'static str {
    if !is_credit_withdrawal(kind) {
        return NO_QUOTE;
    }
    match status {
        WITHDRAW_NO_CREDIT => "Nothing to withdraw yet.",
        WITHDRAW_FEE_CHARGED => "The token moved a different amount; nothing was sent.",
        _ => NO_QUOTE,
    }
}
