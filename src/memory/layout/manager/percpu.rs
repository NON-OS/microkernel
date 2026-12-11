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

//! Per-CPU layout: `get_all_stack_regions` lists each CPU kernel and IST
//! stacks with guard sizes, and `get_percpu_region_for` gives one CPU
//! per-CPU window.

use super::super::constants::*;
use super::super::types::*;
use super::stack_slots::stack_slot_offset;
use alloc::vec::Vec;

pub fn get_all_stack_regions() -> Vec<StackRegion> {
    let mut regions = Vec::with_capacity((MAX_CPUS as usize) * (1 + IST_STACKS_PER_CPU));
    for cpu_id in 0..MAX_CPUS {
        let stack_base = PERCPU_BASE.saturating_add((cpu_id as u64).saturating_mul(PERCPU_STRIDE));
        regions.push(StackRegion {
            base: stack_base.saturating_add(stack_slot_offset(0)),
            size: KSTACK_SIZE,
            guard_size: GUARD_PAGES * PAGE_SIZE,
            cpu_id: Some(cpu_id),
            thread_id: None,
        });
        for ist_num in 0..IST_STACKS_PER_CPU {
            regions.push(StackRegion {
                base: stack_base.saturating_add(stack_slot_offset(ist_num + 1)),
                size: IST_STACK_SIZE,
                guard_size: GUARD_PAGES * PAGE_SIZE,
                cpu_id: Some(cpu_id),
                thread_id: None,
            });
        }
    }
    regions
}

pub fn get_percpu_region_for(cpu_id: u32) -> Option<PercpuRegion> {
    if cpu_id >= MAX_CPUS {
        return None;
    }
    let base = PERCPU_BASE.saturating_add((cpu_id as u64).saturating_mul(PERCPU_STRIDE));
    Some(PercpuRegion { base, size: PERCPU_STRIDE as usize, cpu_id })
}
