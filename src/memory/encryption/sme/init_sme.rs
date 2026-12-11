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

use super::super::error::{MemEncryptionError, MemEncryptionResult};
use super::super::msr;
use super::super::types::EncryptionCapability;
use super::constants::{
    MSR_AMD_SEV_STATUS, MSR_AMD_SYSCFG, SEV_STATUS_ENABLED, SYSCFG_MEM_ENCRYPT_BIT,
};

/// Check the status register appropriate to the host or guest and refuse an unavailable read.
pub fn init_sme(cap: &EncryptionCapability) -> MemEncryptionResult<()> {
    if !cap.sme_supported {
        return Err(MemEncryptionError::NotSupported);
    }
    /*
     * A guest sees the CPUID bits of SME but SYSCFG is that of the host: a hypervisor
     * may refuse it (#GP), and an SEV-ES or SNP guest takes #VC on it. As
     * Linux does, a guest asks the SEV status MSR instead, and only where
     * CPUID reports SEV.
     */
    if cap.hypervisor {
        if !cap.sev_supported {
            return Err(MemEncryptionError::NotSupported);
        }
        // SAFETY: SEV support (CPUID 0x8000001F EAX bit 1) means SEV_STATUS
        // exists, and a guest may read it without a #VC.
        let status = unsafe { msr::read(MSR_AMD_SEV_STATUS) }?;
        return if status & SEV_STATUS_ENABLED != 0 {
            Ok(())
        } else {
            Err(MemEncryptionError::NotSupported)
        };
    }
    // SAFETY: SME support (CPUID 0x8000001F EAX bit 0) is that of AMD, and every
    // such part has SYSCFG.
    let syscfg = unsafe { msr::read(MSR_AMD_SYSCFG) }?;
    if (syscfg & SYSCFG_MEM_ENCRYPT_BIT) == 0 {
        return Err(MemEncryptionError::NotSupported);
    }
    Ok(())
}
