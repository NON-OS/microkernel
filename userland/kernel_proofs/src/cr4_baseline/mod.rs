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

//! Every CPU carries CR4.MCE and CR4.DE where the part has them, whatever
//! its CR4 started as (NKA-2026-153). The pure rule of the kernel is included by
//! path; the glue test reads the bring-up that applies it.

#[path = "../../../../src/memory/mmu/mmu/protect/cr4/baseline.rs"]
pub mod rule;
#[cfg(test)]
mod tests;
