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

//! The AP trampoline assembly: the source blob and the symbols that mark its
//! start, end and the patched PML4, stack, entry, CPU id and ready slots.

mod source;
mod symbols;

pub(super) use symbols::{
    nonos_ap_trampoline_cpu_id, nonos_ap_trampoline_end, nonos_ap_trampoline_entry,
    nonos_ap_trampoline_pml4, nonos_ap_trampoline_ready, nonos_ap_trampoline_stack,
    nonos_ap_trampoline_start,
};
