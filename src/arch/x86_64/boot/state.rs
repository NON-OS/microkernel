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

//! Re-exports the boot state operations: stage, error, completion, boot
//! TSC and exception counter accessors, and `get_stats`.

pub use super::state_ops::{
    get_boot_tsc, get_error, get_exception_count, get_stage, get_stage_tsc,
    increment_exception_count, is_complete, set_boot_tsc, set_complete, set_error, set_stage,
};
pub use super::state_stats::get_stats;
