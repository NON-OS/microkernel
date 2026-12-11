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

use super::error::{MemEncryptionError, MemEncryptionResult};
use super::types::EncryptionCapability;

const MSR_IA32_TME_CAPABILITY: u32 = 0x981;
const MSR_IA32_TME_ACTIVATE: u32 = 0x982;

const TME_ENABLE_BIT: u64 = 1 << 1;
const TME_LOCKED_BIT: u64 = 1 << 0;

pub fn init_tme(cap: &EncryptionCapability) -> MemEncryptionResult<()> {
    if !cap.tme_supported {
        return Err(MemEncryptionError::NotSupported);
    }
    // SAFETY: tme_supported (CPUID 7 ECX bit 13, checked above) means the
    // TME MSRs exist.
    let tme_cap = unsafe { rdmsr(MSR_IA32_TME_CAPABILITY) };
    if tme_cap == 0 {
        return Err(MemEncryptionError::HardwareError);
    }
    Ok(())
}

pub fn enable_tme(cap: &EncryptionCapability) -> MemEncryptionResult<()> {
    if !cap.tme_supported {
        return Err(MemEncryptionError::NotSupported);
    }
    // SAFETY: tme_supported, checked above, means TME_ACTIVATE exists.
    let activate = unsafe { rdmsr(MSR_IA32_TME_ACTIVATE) };
    /*
     * Reported as firmware left it, never turned on here. Writing Lock and
     * Enable over an unlocked MSR whose algorithm bits (63:48) firmware left
     * zero is a #GP, and TME turned on this late leaves what DRAM already
     * holds in plaintext.
     */
    if activate & TME_LOCKED_BIT != 0 && activate & TME_ENABLE_BIT != 0 {
        Ok(())
    } else {
        Err(MemEncryptionError::NotSupported)
    }
}

pub fn get_tme_keyid_bits(cap: &EncryptionCapability) -> u8 {
    cap.keyid_bits
}

/// # Safety
/// `msr` exists on this part: CPUID reported TME, whose MSRs these are.
unsafe fn rdmsr(msr: u32) -> u64 {
    let (low, high): (u32, u32);
    // SAFETY: the MSR exists (this function contract); a read changes no
    // machine state.
    unsafe {
        core::arch::asm!("rdmsr", in("ecx") msr, out("eax") low, out("edx") high);
    }
    ((high as u64) << 32) | (low as u64)
}
