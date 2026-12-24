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

//! A dying process gives back its reply endpoint only while it owns it, so
//! a relaunch under the same name keeps the one it registered (ledger H-19).
//! refused_tests.rs runs the teardown of a signed install refused at its
//! place, and refused_order_tests.rs replays it in the order install.rs
//! makes its steps: no reply name is left, and the slot is free again.

#[cfg(test)]
#[path = "../../../../src/services/registry/adopt.rs"]
mod adopt;
#[cfg(test)]
mod churn_load_tests;
#[path = "../../../../src/services/registry/endpoint.rs"]
mod endpoint;
#[cfg(test)]
#[path = "../../../../src/services/registry/error.rs"]
mod error;
#[cfg(test)]
mod lookup_load_tests;
#[cfg(test)]
mod refused_order_tests;
#[cfg(test)]
mod refused_tests;
#[cfg(test)]
mod table;
#[path = "../../../../src/services/registry/reply_owner.rs"]
mod take;
#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "../../../../src/services/registry/unregister.rs"]
mod unregister;

#[cfg(test)]
pub use table::ENDPOINTS;
