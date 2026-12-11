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
//! What an AArch64 CPU has. NEON is in every AArch64 target the engine is
//! built for. Whether the dot-product extension is there lives in a system
//! register that user code may not read on every OS, so the engine takes it
//! from the build, or from the host, which asks its OS (the hwcaps of Linux, the
//! NONOS kernel CPU record) and declares it (`declared`).

use super::declared::declared;
use tide_abi::CpuClass;

pub fn available(class: CpuClass) -> bool {
    match class {
        CpuClass::ArmNeon => cfg!(target_feature = "neon"),
        CpuClass::ArmDot => {
            cfg!(target_feature = "neon") && (cfg!(target_feature = "dotprod") || declared(class))
        }
        _ => false,
    }
}
