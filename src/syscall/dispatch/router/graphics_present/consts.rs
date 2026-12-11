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

//! Errno values for surface presentation: EBUSY while a claimed device
//! holds the boot framebuffer, EFAULT, EINVAL and ENOTSUP.

/// A claimed device holds the boot framebuffer (broker::boot_fb_held).
pub(super) const EBUSY: i32 = 16;
pub(super) const EFAULT: i32 = 14;
pub(super) const EINVAL: i32 = 22;
pub(super) const ENOTSUP: i32 = 95;
