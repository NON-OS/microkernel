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
//! Reassembly, which rebuilds a sealed message fragments as those of a reply.

#[path = "../../capsule_net_nym/src/reply/assembly.rs"]
pub mod assembly;
#[path = "../../capsule_net_nym/src/reply/reassemble/mod.rs"]
pub mod reassemble;
#[path = "../../capsule_net_nym/src/reply/types.rs"]
pub mod types;

pub use reassemble::{Collected, Reassembly};
