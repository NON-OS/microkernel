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

//! The cut proofs: a seeded workload of the calls the kernel volume makes,
//! run once over the recording disk, then the disk rebuilt as a power cut
//! at every request would leave it and mounted again.

pub mod judge;
pub mod plan;
pub mod run;
pub mod scene;
pub mod tree;
pub mod volume;

#[cfg(test)]
mod at_rest;
#[cfg(test)]
mod import_tests;
#[cfg(test)]
mod pull_tests;
#[cfg(test)]
mod room_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod torn;
#[cfg(test)]
mod two_tests;
