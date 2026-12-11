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

//! Process address spaces: switching, fork, frame references, the
//! lifecycle, operations, PCID allocation, protection, PTE types and flags,
//! and TLB flushes.

mod api;
mod cow;
mod fork;
mod frame_ref;
mod free_tables;
pub mod lifecycle;
mod ops;
mod pcid;
mod protection;
mod pte;
pub mod pte_flags;
mod tlb;
mod types;

pub use api::*;
pub use cow::*;
pub use fork::*;
pub use free_tables::*;
pub use ops::*;
pub use pcid::*;
pub use tlb::*;
pub use types::*;
