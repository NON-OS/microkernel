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

/*
 * The word each CPU keeps in its own IA32_TSC_AUX, which `smp::cpu_id`
 * reads before it asks CPUID (NKA-2026-164). The pure rule of the kernel is
 * included by path.
 */

#[cfg(test)]
mod tests;
#[path = "../../../../src/arch/x86_64/cpu/tsc_aux_word.rs"]
pub mod word;
