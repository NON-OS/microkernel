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

//! The C shims the assembly trampolines call, one per vector, grouped by
//! what the vector pushes. A shim reads the frame the trampoline points it
//! at, forwards to the handler and, off an IST stack, parks a flagged
//! thread on its way back to user. The names are the contract
//! with `exceptions.S`; a rename on either side is a link error, never a
//! silent rebind.

mod errors;
mod faults;
mod irqs;
mod read_frame;
mod user_return;

use read_frame::frame;
use user_return::leave;
