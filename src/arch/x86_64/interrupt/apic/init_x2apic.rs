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

//! `init_x2apic`: enables the APIC with the spurious vector and programs
//! LVTs through MSRs: LINT0, thermal and timer masked, LINT1 as NMI, error
//! on `VEC_ERROR`.

use super::constants::*;
use super::state::x2apic_write;

// Directed-EOI suppression stays off: nothing writes the I/O APIC EOI
// register, so with it on a level-triggered line would never be released.
// LINT0 is masked because devices go through the I/O APIC; LINT1 is the PC
// default NMI input.
pub(super) fn init_x2apic() {
    let svr = SVR_APIC_ENABLE as u64 | VEC_SPURIOUS as u64;
    x2apic_write(IA32_X2APIC_SVR, svr);
    x2apic_write(IA32_X2APIC_LVT_LINT0, LVT_MASKED as u64);
    x2apic_write(IA32_X2APIC_LVT_LINT1, LVT_NMI as u64);
    x2apic_write(IA32_X2APIC_LVT_THERM, LVT_MASKED as u64);
    x2apic_write(IA32_X2APIC_LVT_ERROR, LVT_FIXED as u64 | VEC_ERROR as u64);
    x2apic_write(IA32_X2APIC_LVT_TIMER, LVT_MASKED as u64);
}
