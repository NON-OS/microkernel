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

//! What a thought may reach, pure: the labels of the folders and memory it
//! is granted, the tools it may call, and whether it may use the network.
//! A grant set only narrows: a forked thought holds what both its parent
//! and its request name, never more, so nothing a thought reads or is told
//! can widen it. A refused request names what it asked for, so it can be
//! recorded; recall keeps only records whose label is granted, before any
//! ranking sees them (docs/roadmap/memory.md).

mod check;
mod narrow;
mod recall;
mod types;

pub use check::check;
pub use narrow::narrow;
pub use recall::{recall, Recalled};
pub use types::{Grants, Label, Refusal, Request};
