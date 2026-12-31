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

//! The listings whose run gets a keep role beside it: those whose home can
//! be kept across a power off, when the person chooses to keep it. The keep
//! role writes nothing until the run role asks, and a live session asks
//! nothing.

/// The runs that keep a home, each named as the personality is given it
/// (family.rs package_arg): the listing `linux.kali.nonos-simplex-core`.
pub(crate) const KEEPING: [&str; 1] = ["deb:nonos-simplex-core"];

pub fn keeps(package: &str) -> bool {
    KEEPING.contains(&package)
}
