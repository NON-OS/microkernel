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

//! The network the browser starts on, read from the policy store.

use super::choice::{choose, Network};

/// Start from the default network of the system, which setup asks for and
/// Settings changes, as nonos_route_choice reads and maps it: the mixnet when
/// the store holds none or cannot be asked. The choice of the reader in the
/// browser still wins after.
pub fn from_system_default() {
    use nonos_route_choice::Choice;
    match nonos_route_choice::read().choice {
        #[cfg(feature = "direct-route")]
        Choice::Direct => choose(Network::Direct),
        Choice::Tor => choose(Network::Tor),
        Choice::Nym => choose(Network::Nym),
    }
}
