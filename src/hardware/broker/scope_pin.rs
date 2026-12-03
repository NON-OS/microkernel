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

//! A scope row held to one location (scope.rs): the lab card's pins. Pure:
//! kernel_proofs mounts this file alone for its Kani harness.

/// A PCI function's location: segment, bus, device, function.
pub(crate) type Bdf = (u16, u8, u8, u8);

/// A row held to one location as well as its ids: the service, the lab
/// card's location, and whether the service may claim only the function
/// there (true, the lab card's driver) or every function but it (false, the
/// uplink driver of the same kind). Only a lab build has any.
pub(crate) type Pin = (&'static str, Bdf, bool);

/// Whether `service` may claim a function at `at` under `pins`. A service
/// with no pin is not held to a location; one with a pin is held to it, and
/// a function whose location is not known is not admitted to it.
pub(crate) fn pinned(pins: &[Pin], service: &str, at: Option<Bdf>) -> bool {
    pins.iter()
        .filter(|(s, _, _)| *s == service)
        .all(|(_, lab, only)| at.is_some_and(|a| (a == *lab) == *only))
}
