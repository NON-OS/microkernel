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

//! LAPIC timer programming: `timer_enable` picks TSC deadline mode when
//! available or a calibrated periodic count, plus `timer_oneshot`,
//! `timer_deadline_tsc` and `timer_current`.

use super::constants::*;
use super::mmio::{mmio_r32, mmio_w32};
use super::state::*;
use super::timer_mode::{calibrate_timer, divider_to_code, TimerMode};
use crate::memory::proof::{self, CapTag};
use core::sync::atomic::Ordering;

pub fn timer_enable(hz: u32, divider: u8) -> TimerMode {
    if TSC_DEADLINE_MODE.load(Ordering::Acquire) {
        if X2APIC_MODE.load(Ordering::Acquire) {
            x2apic_write(IA32_X2APIC_LVT_TIMER, LVT_TIMER_TSC_DEADLINE as u64 | VEC_TIMER as u64);
        } else {
            mmio_w32::<LAPIC_LVT_TIMER>(LVT_TIMER_TSC_DEADLINE | VEC_TIMER as u32);
        }
        proof::audit_phys_alloc(0xDEAD_1000u64, 1, CapTag::KERNEL);
        return TimerMode::TscDeadline;
    }
    let div_code = divider_to_code(divider);
    let init_count = calibrate_timer(hz);
    if X2APIC_MODE.load(Ordering::Acquire) {
        x2apic_write(IA32_X2APIC_DIV, div_code as u64);
        x2apic_write(IA32_X2APIC_LVT_TIMER, LVT_TIMER_PERIODIC as u64 | VEC_TIMER as u64);
        x2apic_write(IA32_X2APIC_INITCNT, init_count as u64);
    } else {
        mmio_w32::<LAPIC_DIV>(div_code);
        mmio_w32::<LAPIC_LVT_TIMER>(LVT_TIMER_PERIODIC | VEC_TIMER as u32);
        mmio_w32::<LAPIC_INITCNT>(init_count);
    }
    proof::audit_phys_alloc(0xFEE00000u64, hz as u64, CapTag::KERNEL);
    TimerMode::Periodic
}

pub fn timer_oneshot(ticks: u32, divider: u8) {
    let div_code = divider_to_code(divider);
    if X2APIC_MODE.load(Ordering::Acquire) {
        x2apic_write(IA32_X2APIC_DIV, div_code as u64);
        x2apic_write(IA32_X2APIC_LVT_TIMER, VEC_TIMER as u64);
        x2apic_write(IA32_X2APIC_INITCNT, ticks as u64);
    } else {
        mmio_w32::<LAPIC_DIV>(div_code);
        mmio_w32::<LAPIC_LVT_TIMER>(VEC_TIMER as u32);
        mmio_w32::<LAPIC_INITCNT>(ticks);
    }
}

#[inline]
pub fn timer_deadline_tsc(tsc: u64) {
    // SAFETY: IA32_TSC_DEADLINE only arms the local APIC timer to fire at
    // `tsc`; it exists where the timer was put in TSC-deadline mode.
    unsafe { wrmsr(IA32_TSC_DEADLINE, tsc) };
}

pub fn timer_current() -> u32 {
    if X2APIC_MODE.load(Ordering::Acquire) {
        rdmsr(IA32_X2APIC_CURRCNT) as u32
    } else {
        mmio_r32::<LAPIC_CURRCNT>()
    }
}
