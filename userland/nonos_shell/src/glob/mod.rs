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

//! Pathname expansion, as a POSIX shell does it: `*`, `?` and `[...]` in
//! the unquoted words of a line, matched against the directory listings a
//! caller supplies, the matches sorted, a pattern with no match left as it
//! was typed. Pure, so the host proofs drive it whole.

mod budget;
mod class;
mod line;
mod matcher;
mod named;
mod path;
mod pattern;

pub use budget::{Budget, BOTH_QUOTES, MAX_LISTED, MAX_NAMES, TOO_MANY_LISTED, TOO_MANY_NAMES};
pub use line::glob_line;
pub use matcher::matches;
pub use path::{expand_word, Listed};
pub use pattern::{has_meta, literal, tokens, Tok};
