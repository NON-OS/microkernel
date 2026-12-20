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

//! Writing an exFAT volume: a file written whole, a directory made, an entry
//! removed, in the order a cut can stand: the new bytes, the bitmap and
//! chain that claim them, the entry set that names them, then the old
//! clusters freed. A cut leaves the old file or the new one, at worst with
//! clusters claimed that no set names.

mod alloc_map;
mod dir;
mod grow;
mod meta;
mod ops;
mod place;
mod sets;
mod steps;
