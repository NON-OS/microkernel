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

//! The boot query API surface: re-exports boot stage, error, TSC, exception
//! count, SIMD support and kernel stack getters, and CPU identity getters.

pub use super::api_boot::{
    boot_error, boot_stage, boot_tsc, exception_count, increment_exception_count, is_boot_complete,
    kernel_stack, simd_support,
};
pub use super::api_cpu::{cpu_family, cpu_features, cpu_model, cpu_stepping};
