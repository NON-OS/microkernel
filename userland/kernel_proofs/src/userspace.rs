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

//! The holder token of LocalSign, at the path the kernel gives it, so the
//! start record and the start beside a spec name it as the kernel does
//! (src/userspace/sign_holder.rs). Mounted outside the test build, as the
//! record that names it is (security/local_build). The release strip of a
//! tool start is mounted the same way, under tool_capsules.

#[cfg(test)]
mod holder_thread_tests;
#[path = "../../../src/userspace/sign_holder.rs"]
pub mod sign_holder;
pub mod tool_capsules;
