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

//! The route the person has chosen, as net.anon asks it: whether it lets
//! net.anon connect (manager/route_wait_rule.rs, carries). Apart from the
//! manager, which the host proofs compile whole, so they can stand in for
//! the policy store this reads.

use nonos_route_choice::Choice;

use crate::manager::route_wait_rule::carries;

/// Whether the route chosen now lets net.anon connect.
pub fn carried() -> bool {
    let choice = nonos_route_choice::read().choice;
    carries(choice == Choice::Tor, choice.is_direct())
}
