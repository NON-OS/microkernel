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

//! `GicDistributor`: a handle on one distributor register window, built only
//! inside the gic module from a base the boot path vouched for.

pub struct GicDistributor {
    pub(super) base: u64,
}

impl GicDistributor {
    /// Within the gic module every base handed to this is the window init_gic
    /// or msi::describe was given (their callers vouch for it), or a frame
    /// found inside that window; nothing outside the module can build one.
    pub(in crate::arch::aarch64::gic) fn new(base: u64) -> Self {
        Self { base }
    }
}
