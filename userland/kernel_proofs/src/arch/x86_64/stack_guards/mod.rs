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
//! The stacks of each CPU, the kernel stack and the seven IST stacks, as
//! src/arch/x86_64/gdt lays them out and arms their guards, with the unmap
//! of an image page stood in (memory/paging/manager.rs), and the rule by
//! which an application processor goes on with the guards it armed.

#[path = "../../../../../../src/arch/x86_64/gdt"]
pub mod gdt {
    pub mod constants;
    pub mod guarded_stack;
    pub mod percpu_guards;
    pub mod percpu_stacks;

    /// The guards of `stacks` taken out, as a CPU arms its own block.
    pub fn arm(stacks: &percpu_stacks::CpuStacks) -> usize {
        percpu_guards::arm(stacks)
    }

    /// How many guards one block holds.
    pub const fn guards_per_cpu() -> usize {
        percpu_guards::GUARDS_PER_CPU
    }
}

/// Whether an AP may go on with what it armed, as src/smp/ap decides.
#[path = "../../../../../../src/smp/ap/guard_check.rs"]
mod guard_check;

#[cfg(test)]
mod tests;
