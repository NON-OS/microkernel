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

//! Docking and undocking in words a person reads, said after the counted
//! line (`dock.rs`). Pure: the host proofs mount it.

pub(crate) const DOCKED: &[u8] =
    b"The laptop was docked: the devices of the dock are looked for now";
pub(crate) const NOT_DOCKED: &[u8] =
    b"The dock did not answer when asked to dock: its devices are not used";
pub(crate) const UNDOCKED: &[u8] = b"The laptop was undocked: the devices of the dock are let go";
