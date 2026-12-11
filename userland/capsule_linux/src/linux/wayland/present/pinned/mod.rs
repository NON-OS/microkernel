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

//! A Linux window shown from the buffer of the client, pinned in place
//! (MkPeerPin), drawn by the compositor over the frame of the window as the
//! the content of the layer (OP_LAYER_CONTENT): no pixel of it is read out of the
//! guest or laid by the bridge. The copy path (damage_part, show) stays
//! for every commit the pin does not fit, and for every pin refused.

mod ground;
pub mod held;
mod layer;
mod leave;
pub mod pins;
mod plan;
pub mod rule;
pub mod show;
pub mod span;
