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

//! The default network as Settings offers it: only the routes this build
//! carries (nonos_route_choice), so a release build offers no Direct, and a
//! stored byte shown as the route the system takes it as.

use nonos_policy_proto::{max_of, Field};
use nonos_route_choice::{choice, Choice};

/// The highest route byte Settings may store: Direct only in a build that
/// carries it.
pub fn route_max() -> u8 {
    (0..=max_of(Field::NetworkRoute)).rev().find(|b| Choice::from_known(*b).is_some()).unwrap_or(0)
}

/// The route a stored byte is taken as: a release the Direct byte of the build, or
/// one this build does not know, is the Nym mixnet.
pub fn route_taken(stored: u8) -> u8 {
    choice(Some(stored)).choice.byte()
}
