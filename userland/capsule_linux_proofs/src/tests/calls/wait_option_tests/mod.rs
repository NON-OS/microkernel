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

//! wait4 and waitid read their options as the int they are, refuse what
//! kernel_wait4 and kernel_waitid refuse with EINVAL, and take what musl
//! passes for __WCLONE, an int whose sign fills the upper half of the register.
//! A pidfd turns readable once its child ends, and its waitid reaps it;
//! pidfd_open refuses as Linux 6.1 does, in its order.

mod pidfd;
mod pidfd_open;
mod wait4;
mod waitid;
