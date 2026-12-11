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
//! CPU classes by the names the bench programs take.

use tide_engine::CpuClass;

const NAMES: [(&str, CpuClass); 4] = [
    ("scalar", CpuClass::Scalar),
    ("avx2", CpuClass::X86V3),
    ("avx512", CpuClass::X86Avx512),
    ("vnni", CpuClass::X86Vnni),
];

pub fn class_named(name: &str) -> Option<CpuClass> {
    NAMES.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}
