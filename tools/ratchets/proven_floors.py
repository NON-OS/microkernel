#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The numbers proven_functions.py holds the tree to."""

# Raise these when the numbers improve. They may never be lowered, except when
# the code a proof covered is deleted: 1756a547 removed the zk_kernel field and
# range code with the curve proof, and its five extracted functions with it
# (987 to 982 proven, 494 to 492 substantive). 074a3a9d deleted the three
# paging statistics getters memory_paging_stats_query extracted (982 to 979).
# Removing the compat MSI builders left MsiInfo::max_vectors with no caller,
# and it went with them (979 to 978). The PAC key and capability page crates
# (nonos_x_pac_key, nonos_x_cap_pages) were retired with their one extracted
# function each, packey_new and best_leaf_level, when the code they mirrored was
# removed from the kernel (1176 to 1174). Deleting the ELF loader's dead
# trees (dynlink, embedded, reloc, stack, symbol and eleven more, with the
# loader's own unused load, dynamic and section paths) retired the bindings of
# 21 functions with them: in_range and is_supported from the elf crate, and the
# whole apply_range, core_section, elf_dynlink_info_state,
# elf_loader_image_dynamic, elf_stack_layout_layout_info,
# elf_symbol_resolver_resolved and registry_version crates. The elf crate now
# extracts the loader's live relocation bound, covers, in their place, one
# function proven (1174 - 21 + 1 = 1154; substantive 533 - 7 + 1 = 527).
# boot_memory was deleted when asid_store took over its handoff-time writes,
# and the align crate's boot_align_up and boot_align_down went with its
# helpers (1154 to 1152; substantive 527 to 525).
FLOOR = 1152
GAP_CEILING = 0
# Functions carrying a property beyond "this wrapper is its method". That
# wrapper theorem is real, and it is what ties a manifest entry to the method a
# theorem talks about, but on its own it says nothing about behaviour. Counting
# the two together would be the inflation this file exists to stop.
SUBSTANTIVE_FLOOR = 525
