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

//! The SBI HSM extension id and its function ids.

pub(super) const EID_HSM: usize = 0x48534D;
pub(super) const FID_HART_START: usize = 0;
pub(super) const FID_HART_STOP: usize = 1;
pub(super) const FID_HART_GET_STATUS: usize = 2;
pub(super) const FID_HART_SUSPEND: usize = 3;
