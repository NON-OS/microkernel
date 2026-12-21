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

//! net.anon's `cell` module as far as the wire's limits reach: the geometry
//! that sizes a relay cell's body.

#[path = "../../capsule_net_anon/src/cell/geometry.rs"]
pub mod geometry;

pub use geometry::RELAY_BODY_BYTES;

/// The relay message header, with the offsets above.
#[path = "../../capsule_net_anon/src/cell/relay"]
pub mod relay {
    pub mod header;
    pub use header::{body, pack, unpack, RelayHeader};
}
