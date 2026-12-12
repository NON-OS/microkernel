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

/* A request only the desktop shell may send. */
pub(in super::super) const E_PERM: i32 = -1;
/* A listing id another source already holds. */
pub(in super::super) const E_EXIST: i32 = -17;
pub(in super::super) const E_INVAL: i32 = -22;
pub(in super::super) const E_NODATA: i32 = -61;
pub(in super::super) const E_KEYREJECTED: i32 = -129;
pub(in super::super) const E_STALE: i32 = -116;
pub(in super::super) const E_MSGSIZE: i32 = -90;
/* A review asked on a boot that keeps nothing: no review key is kept. */
pub(in super::super) const E_ROFS: i32 = -30;
/* A review written here that the disk did not take: nothing was kept. */
pub(in super::super) const E_IO: i32 = -5;
