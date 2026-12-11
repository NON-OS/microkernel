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

//! Queueing a function call for one CPU, for all of them, or for every
//! other one, and raising the CallFunction IPI that runs it there.

use core::sync::atomic::AtomicBool;

use super::super::types::{IpiFn, IpiWork};
use super::queues::IPI_QUEUES;
use crate::arch::interrupt_controller::{send_ipi, Ipi};
use crate::interrupts::disable_interrupts_guard;
use crate::smp::{cpu_count, cpu_id, get_cpu};

pub fn call_on_cpu(target_cpu: usize, func: IpiFn, arg: usize) -> Result<(), &'static str> {
    if target_cpu >= cpu_count() {
        return Err("Invalid CPU ID");
    }

    if target_cpu == cpu_id() {
        func(arg);
        return Ok(());
    }

    let cpu = get_cpu(target_cpu).ok_or("CPU not found")?;
    if !cpu.is_online() {
        return Err("CPU is offline");
    }

    let work = IpiWork { func, arg, done: AtomicBool::new(false) };

    {
        let _irq = disable_interrupts_guard();
        if !IPI_QUEUES[target_cpu].lock().push(work) {
            return Err("IPI queue full");
        }
    }

    send_ipi(cpu.get_apic_id(), Ipi::CallFunction).map_err(|_| "IPI not deliverable")?;

    Ok(())
}

pub fn call_on_all(func: IpiFn, arg: usize) {
    let count = cpu_count();
    let self_cpu = cpu_id();

    for cpu in 0..count {
        if cpu == self_cpu {
            func(arg);
        } else {
            let _ = call_on_cpu(cpu, func, arg);
        }
    }
}

pub fn call_on_others(func: IpiFn, arg: usize) {
    let count = cpu_count();
    let self_cpu = cpu_id();

    for cpu in 0..count {
        if cpu != self_cpu {
            let _ = call_on_cpu(cpu, func, arg);
        }
    }
}
