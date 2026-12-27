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
/* A deposit into the depth 26 pool, from the amount typed to the last
 * receipt: what was asked, the calls the shield answered, which of them
 * is next, and the one under review. */

use alloc::string::String;
use alloc::vec::Vec;

use crate::wallet::send::Draft;
use crate::wallet::shield::pool_plan::CallHead;

/* What the calls under way do. */
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Deposit,
    Send,
    Withdraw,
    Insert,
    Claim,
}

#[derive(Default)]
pub struct PoolFlow {
    /* What the wallet asked for, kept to check the answer against. */
    pub kind: Kind,
    pub asset: [u8; 20],
    pub units: u64,
    pub base: u128,
    /* Who a withdrawal or a claim pays out of the pool. */
    pub receiver: [u8; 20],
    /* The receiver as typed: the nox1 address paid, or the account. */
    pub to: String,
    /* The calls, in the order they are sent, and the next. */
    pub calls: Vec<CallHead>,
    pub at: usize,
    /* The call under review: what Confirm signs, byte for byte. */
    pub draft: Option<Draft>,
    /* An insert's payments of this account put in the tree and left
     * waiting, as the shield said (pool_again). */
    pub inserted: Option<(u32, u32)>,
}
