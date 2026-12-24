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

//! The slot a host serves: a fixed one's card, or a removable one's, which
//! comes and goes. Before each request a removable slot reads its card
//! detect and the removal the host latched: a card that left is dropped, a
//! card that came is brought up once, and data waits until GEOMETRY has
//! described the card that is there.

mod change;
mod failed;
mod parts;
pub mod policy;
mod refresh;
pub mod serve;
mod state;

pub use parts::HostParts;
pub use state::Slot;
