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

use alloc::vec::Vec;

use crate::wallet::send::Draft;
use crate::wallet::shield::pool_plan::CallHead;

#[derive(Default)]
pub struct PoolFlow {
    /* What the wallet asked for, kept to check the answer against. */
    pub asset: [u8; 20],
    pub units: u64,
    pub base: u128,
    /* The calls of the deposit, in the order they are sent, and the next. */
    pub calls: Vec<CallHead>,
    pub at: usize,
    /* The call under review: what Confirm signs, byte for byte. */
    pub draft: Option<Draft>,
}
