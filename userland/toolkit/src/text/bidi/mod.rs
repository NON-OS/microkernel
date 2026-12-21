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

//! Right-to-left text in a line of words, by the Unicode bidirectional
//! algorithm (UAX #9) reduced to what a line of words needs: each word's
//! direction from its first strong character, embedding levels for the
//! line, and the words in the order they are shown. It is the algorithm
//! the browser lays its lines out by, over plain words, so every app that
//! shows a line of mixed text orders it the same way.

mod class;
mod levels;
mod line;
mod order;

pub use class::{class, is_rtl, Class};
pub use levels::levels;
pub use line::{needs_bidi, shown, visual, Placed};
pub use order::{mirror, order};
