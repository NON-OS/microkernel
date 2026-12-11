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

//! The x86_64 task switch paths: dispatch, first user entry, user context
//! resume with its validation, kernel thread resume and the unsaved retry.

mod dispatch;
mod first_entry;
mod kernel_thread;
mod resume;
mod retry_unsaved;
mod user_rsp;
mod validate_resume;

pub(crate) use dispatch::switch_to_user_pcb_x86_64;
