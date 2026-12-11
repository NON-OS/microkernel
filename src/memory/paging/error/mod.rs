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

//! The paging error module: `PagingError`, `PagingResult`, `PageFaultInfo`,
//! and the message, conversion and recoverability impls.

mod convert;
mod display;
mod fault_info;
mod impls;
mod impls_recover;
mod types;

pub use fault_info::PageFaultInfo;
pub use types::{PagingError, PagingResult};
