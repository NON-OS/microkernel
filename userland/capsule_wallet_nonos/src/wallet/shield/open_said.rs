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

//! What an open says, and where the older pool is.

/* Said by a step of the older pool asked where that pool is not: on every
 * network of a release, and off Sepolia in a development build. */
pub const ELSEWHERE: &str = "This step is not part of the shielded pool on this network.";

/* Whether the picked network has the older pool; in a release none has. */
pub fn here() -> bool {
    nonos_nox_config::SEPOLIA_SHIELD && crate::wallet::chain::current().shield
}
