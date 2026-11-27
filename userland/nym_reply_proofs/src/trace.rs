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


//! net.nym's serial trace, as a stand-in with the same calls: the host has
//! no serial line to write to.

pub fn say(_stage: &[u8]) {}
pub fn say_num(_stage: &[u8], _value: u64) {}
pub fn say_two(_stage: &[u8], _first: u64, _second: u64) {}
pub fn say_text(_stage: &[u8], _body: &[u8]) {}
