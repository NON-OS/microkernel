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

//! Whether a kernel file is the kernel running now (adr/0024, copy, "The
//! kernel identity"). The footer is read by the file the kernel reads it
//! with for its boot slot, which tests and a fuzz target hold to the
//! loader parser, so the span hashed here is the span the loader hashed.

#[path = "../../../../../src/security/boot/slots/footer.rs"]
mod footer;
mod running;

pub use running::is_running_kernel;
