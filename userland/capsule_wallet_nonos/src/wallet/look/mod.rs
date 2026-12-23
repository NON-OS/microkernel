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

//! The look of the two wallets, Private and Ethereum, as the 0.9.4 design
//! draws them: black ground, a left column with the wordmark, the switch
//! between the two and the places of each, and one main area. Sizes are
//! the design's logical pixels, scaled by the display and the Text size.

pub mod face;
pub mod ink;
pub mod kind;
pub mod pen;
pub mod scroll;
pub mod shapes;
pub mod sidebar;
pub mod sidebar_foot;
pub mod wolf;
mod wolf_art;
