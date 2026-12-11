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
//! What one packet carries: sealed to a recipient, and opened by it.

#[path = "../../capsule_net_nym/src/payload/build.rs"]
pub mod build;
#[path = "../../capsule_net_nym/src/payload/open.rs"]
pub mod open;
#[path = "../../capsule_net_nym/src/payload/shared.rs"]
pub mod shared;

pub use build::build_payload;
pub use open::{open_payload, Unopened};
