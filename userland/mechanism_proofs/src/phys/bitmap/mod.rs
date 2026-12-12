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

// The real bit-index arithmetic the frame bitmap runs. The kernel bounds-
// checked view (`view.rs`) calls exactly these. Exercised only by the test
// and kani targets.
#[allow(dead_code)]
#[path = "../../../../../src/memory/phys/bitmap/index.rs"]
pub mod index;

// The kernel bitmap view and the scans over it, run against a heap buffer
// with a guard byte after the map (tests.rs).
#[cfg(any(test, kani))]
#[path = "../../../../../src/memory/phys/bitmap/contiguous.rs"]
pub mod contiguous;
#[cfg(any(test, kani))]
#[path = "../../../../../src/memory/phys/bitmap/count.rs"]
pub mod count;
#[cfg(any(test, kani))]
#[path = "../../../../../src/memory/phys/bitmap/range.rs"]
pub mod range;
#[cfg(test)]
mod tests;
#[cfg(any(test, kani))]
#[path = "../../../../../src/memory/phys/bitmap/view.rs"]
pub mod view;
#[cfg(any(test, kani))]
#[path = "../../../../../src/memory/phys/bitmap/word_scan.rs"]
pub mod word_scan;
