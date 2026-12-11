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
//! The table of the SME class: the dot-product kernels for rows one at a time,
//! the outer products of the streaming unit for sixteen rows (`arm_sme`).

use super::arm_dot::dot;

super::arm_table::arm_table!(
    SME,
    tide_abi::CpuClass::ArmSme,
    "neon,dotprod",
    dot,
    Some(super::arm_sme::rows16)
);
