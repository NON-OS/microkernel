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

//! SplitMix64 constants: the golden increment, the two mix multipliers, and
//! the fallback seed.

pub const SPLITMIX64_GOLDEN: u64 = 0x9e3779b97f4a7c15;
pub const SPLITMIX64_MIX1: u64 = 0xbf58476d1ce4e5b9;
pub const SPLITMIX64_MIX2: u64 = 0x94d049bb133111eb;
pub const FALLBACK_SEED: u64 = 0x1337deadbeef4242;
