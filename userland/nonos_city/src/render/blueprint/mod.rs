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
//! The Blueprint look: the city as a schematic in the neon of the terminal on
//! ink, every line a state. A building is the wireframe of the prism the
//! model look raises on the same plot, its height the same floors; its
//! edges say the state of its task, its roof the share of tests passing. The
//! camera, the layout and the depth order are those of the model look, so the two
//! draw the same city from the same records.

mod draw;
mod ink;
mod landmarks;
mod state;

pub use draw::draw;
pub use ink::line;
pub use state::{state_of, State};
