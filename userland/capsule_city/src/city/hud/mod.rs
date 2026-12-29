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
//! The heads-up display over the city: the mode, the numbers, the keys, and
//! what the mode in play shows.

pub(crate) mod agents;
pub(crate) mod agora;
pub mod approvals;
mod display;
pub(crate) mod fault;
pub mod keys;
pub mod layout;
mod legend;
mod map;
pub(crate) mod numbers;
mod proofs;
mod receipt;
pub(crate) mod recordings;
pub mod room;
pub(crate) mod slider;
mod spectate;
mod stacked;
mod state;
mod street;
pub(crate) mod style;
mod tags;
pub(crate) mod top;
pub mod words;
pub(crate) mod work;

pub use agora::{AgoraView, PeerLine};
pub use display::paint;
#[cfg(test)]
pub use map::foot;
pub use map::{foot_at, paint as paint_map};
pub use state::{opens_on, Hud, Slider};
pub use tags::paint as paint_tags;
