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

//! Per-CPU bring-up: SCTLR_EL1 setup, FP and SIMD access, then an
//! instruction cache invalidate.

use super::control::enable_fp_simd;
use super::icache::configure_cache;
use super::sctlr::configure_sctlr;

pub fn init_cpu() {
    configure_sctlr();
    enable_fp_simd();
    configure_cache();
}
