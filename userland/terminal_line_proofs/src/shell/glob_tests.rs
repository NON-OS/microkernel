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

//! The pathname expansion of nonos_shell (`glob`), driven through its
//! matcher, one word over a stand-in tree, and whole lines read back by
//! the parser.

#[cfg(test)]
mod line_tests;
#[cfg(test)]
mod match_tests;
#[cfg(test)]
mod tree;
#[cfg(test)]
mod word_tests;
