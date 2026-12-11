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

//! `init`: enables the local APIC once per CPU, switches to x2APIC mode
//! where CPUID offers it, programs the LVTs, clears TPR, records TSC
//! deadline support and the APIC id, and logs the chosen mode.

use super::constants::*;
use super::error::{ApicError, ApicResult};
use super::init_x2apic::init_x2apic;
use super::init_xapic::init_xapic;
use super::ops::{read_id_internal, set_tpr};
use super::state::*;
use crate::memory::proof::{self, CapTag};
use core::sync::atomic::Ordering;

/// # Safety
/// Once per CPU at bring-up, with interrupts off and the IDT holding gates
/// for the spurious, error and timer vectors the LVTs name.
pub unsafe fn init() -> ApicResult<()> {
    // SAFETY: the contract of this fn. IA32_APIC_BASE only gains its enable bit,
    // then the x2APIC bit where CPUID offers x2APIC; the LVTs written next
    // are masked or name vectors with gates.
    unsafe {
        if INITIALIZED.swap(true, Ordering::SeqCst) {
            return Err(ApicError::AlreadyInitialized);
        }
        if !has_xapic() {
            INITIALIZED.store(false, Ordering::SeqCst);
            return Err(ApicError::NotSupported);
        }

        let mut base = rdmsr(IA32_APIC_BASE);
        base |= APIC_BASE_ENABLE;
        wrmsr(IA32_APIC_BASE, base);

        if has_x2apic() {
            wrmsr(IA32_APIC_BASE, rdmsr(IA32_APIC_BASE) | APIC_BASE_X2);
            X2APIC_MODE.store(true, Ordering::Release);
            init_x2apic();
        } else {
            X2APIC_MODE.store(false, Ordering::Release);
            init_xapic()?;
        }

        set_tpr(0);
        TSC_DEADLINE_MODE.store(has_tsc_deadline(), Ordering::Release);
        let apic_id = read_id_internal();
        CACHED_ID.store(apic_id, Ordering::Release);
        proof::audit_phys_alloc(0xA11C_0000, 0x1017_u64, CapTag::KERNEL);
        crate::log::logger::log_info!(
            "[APIC] mode={} id={} tsc_deadline={}",
            if is_x2apic() { "x2APIC" } else { "xAPIC" },
            apic_id,
            supports_tsc_deadline()
        );
        Ok(())
    }
}

/// # Safety
/// As init.
pub unsafe fn init_apic() -> ApicResult<()> {
    // SAFETY: the contract of this fn, passed on.
    unsafe { init() }
}
