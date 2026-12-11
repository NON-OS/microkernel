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

//! STIBP control: `stibp_enable` and `stibp_disable` set or clear the STIBP
//! bit in `IA32_SPEC_CTRL` when CPUID reports the feature.

use super::constants::{MSR_IA32_SPEC_CTRL, SPEC_CTRL_STIBP};
use super::cpuid_spec;
use super::msr::{rdmsr, wrmsr};

#[inline(always)]
pub fn stibp_enable() {
    if cpuid_spec::read().stibp {
        // SAFETY: STIBP MSR access is valid when STIBP feature is supported.
        let current = unsafe { rdmsr(MSR_IA32_SPEC_CTRL) };
        // SAFETY: IA32_SPEC_CTRL exists where CPUID reports STIBP (checked above) and
        // is written at ring 0 with only the STIBP bit changed from the value read.
        unsafe {
            wrmsr(MSR_IA32_SPEC_CTRL, current | SPEC_CTRL_STIBP);
        }
    }
}

#[inline(always)]
pub fn stibp_disable() {
    if cpuid_spec::read().stibp {
        // SAFETY: STIBP MSR access is valid when STIBP feature is supported.
        let current = unsafe { rdmsr(MSR_IA32_SPEC_CTRL) };
        // SAFETY: IA32_SPEC_CTRL exists where CPUID reports STIBP (checked above) and
        // is written at ring 0 with only the STIBP bit changed from the value read.
        unsafe {
            wrmsr(MSR_IA32_SPEC_CTRL, current & !SPEC_CTRL_STIBP);
        }
    }
}
