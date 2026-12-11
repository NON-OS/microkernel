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

//! IBRS control: `ibrs_enable` and `ibrs_disable` set or clear the IBRS bit
//! in `IA32_SPEC_CTRL` when CPUID reports the feature.

use super::constants::{MSR_IA32_SPEC_CTRL, SPEC_CTRL_IBRS};
use super::cpuid_spec;
use super::msr::{rdmsr, wrmsr};

#[inline(always)]
pub fn ibrs_enable() {
    if cpuid_spec::read().ibrs {
        // SAFETY: IBRS MSR access is valid when IBRS/IBPB feature is supported.
        let current = unsafe { rdmsr(MSR_IA32_SPEC_CTRL) };
        // SAFETY: IA32_SPEC_CTRL exists where CPUID reports IBRS (checked above) and
        // is written at ring 0 with only the IBRS bit changed from the value read.
        unsafe {
            wrmsr(MSR_IA32_SPEC_CTRL, current | SPEC_CTRL_IBRS);
        }
    }
}

#[inline(always)]
pub fn ibrs_disable() {
    if cpuid_spec::read().ibrs {
        // SAFETY: IBRS MSR access is valid when IBRS/IBPB feature is supported.
        let current = unsafe { rdmsr(MSR_IA32_SPEC_CTRL) };
        // SAFETY: IA32_SPEC_CTRL exists where CPUID reports IBRS (checked above) and
        // is written at ring 0 with only the IBRS bit changed from the value read.
        unsafe {
            wrmsr(MSR_IA32_SPEC_CTRL, current & !SPEC_CTRL_IBRS);
        }
    }
}
