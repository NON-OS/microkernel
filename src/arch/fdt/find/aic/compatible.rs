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

//! The Apple AIC `compatible` strings searched for, newest first, and the
//! `AicVersion` each one maps to.

use super::info::AicVersion;

/// The generic name the nodes of each revision end with. AIC3, from the M3
/// (t8122) on, ends with the name of t8122, which the bindings use as its
/// fallback.
pub(in crate::arch::fdt::find) const NEEDLES: &[&[u8]] =
    &[b"apple,t8122-aic3", b"apple,aic2", b"apple,aic"];

pub(super) fn version(needle: usize) -> AicVersion {
    match needle {
        0 => AicVersion::V3,
        1 => AicVersion::V2,
        _ => AicVersion::V1,
    }
}
