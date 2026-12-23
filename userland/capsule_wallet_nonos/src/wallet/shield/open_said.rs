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

//! What an open says, and where the pool is.

/* Said by every step of NOX Shield asked off the one network it runs on. */
pub const ELSEWHERE: &str = "This step belongs to NOX Shield, which runs on Sepolia. On \
     Ethereum mainnet the Shield screen works with the shielded pool instead.";

/* Whether the picked network has the shield pool. */
pub fn here() -> bool {
    crate::wallet::chain::current().shield
}
