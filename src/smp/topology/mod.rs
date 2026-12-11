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

//! CPU topology: core kinds for hybrid parts, NUMA and cache sharing, and
//! the enumeration and AP list used at bring-up.

mod core_kind;
mod core_kind_record;
pub mod detection;
pub mod types;

pub(crate) use core_kind::CoreKind;
pub(crate) use core_kind_record::{core_kind, is_hybrid, record_core_kind};
pub use types::CpuTopology;

pub use detection::{detect_cpus, get_ap_list};
