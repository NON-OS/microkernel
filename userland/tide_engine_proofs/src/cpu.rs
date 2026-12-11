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
//! The tables this CPU runs. On AArch64 the host asks Linux whether the
//! CPU has the dot-product extension and declares it, as a NONOS host
//! declares what the CPU record shows of the kernel.

use tide_engine::kernels::{self, Kernels};
use tide_engine::CpuClass;

pub fn table(class: CpuClass) -> Option<&'static Kernels> {
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("dotprod") {
        kernels::declare(CpuClass::ArmDot);
    }
    kernels::kernels(class)
}
