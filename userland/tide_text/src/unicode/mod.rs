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
//! The character classes the pre-tokenizers name: \p{L}, \p{N}, \p{P},
//! \p{S}, \p{M} and \s.

mod class;
mod letters;
mod marks;
mod numbers;
mod punctuation;
mod symbols;

pub use class::{is_letter, is_mark, is_number, is_punctuation, is_space, is_symbol};
