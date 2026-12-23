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

//! Boot benchmarks: named and one-shot time marks, measured spans and the
//! micro suite behind its feature.

mod mark;
mod mark_named;
mod mark_once;
pub mod measure;
#[cfg(feature = "nonos-bench-micro")]
pub mod suite;

pub use mark::mark;
pub use mark_named::mark_named;
pub use mark_once::mark_once;
pub use measure::{measure, report, Sample};
