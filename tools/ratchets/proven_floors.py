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
# removed from the kernel (1176 to 1174). Deleting the code nothing called
# retired the bindings that mirrored it, 140 functions, 70 of them
# substantive: the capability token kinds (chain_error, multisig_constants,
# resource_nonce_compose, resource_limits, chain_constants, audit_constants,
# capabilities_chain_chain; 15 and 7), the semaphore (semaphore_pure,
# sys_sync_semaphore_release; 6 and 3), the VGA colours and the IPC bus
# statistics (vga_colors, nonos_channel_stats; 4 and 3), the fd layer, pipes
# and fs context (pipe_buffer, utils_types, procfs_types, context_types,
# cache_types, pipe_types, process_fd_types, procfs_pid_inode, fs_vfs_types; 35
# and 29), the region, DMA, boot-memory and secure-memory layers (fifteen
# crates from types_region_type to memory_secure_memory_error_predicates; 53
# and 20), and the second PCI, serial and VGA stacks with the driver
# validators (vga_constants, pci_types_msix, security_mmio_range,
# drivers_security_lba, drivers_security_pci, arch_x86_64_pci_stats_types,
# arch_x86_64_serial_types, arch_x86_64_serial_writer, x86_64_vga_ops_lock; 27
# and 8). 1174 to 1034 proven, 533 to 463 substantive.
# The developer workbench's decisions (nonos_x_workbench_rule) came in with a
# refinement against formal/'s model for each of their seven functions (1034 to
# 1041, 463 to 470 substantive).
# The workbench record's six transitions (record_* in nonos_x_workbench_rule)
# came with their refinement (1041 to 1047, 470 to 476 substantive).
# The install word and the member admission check (spawn_word,
# record_admits_members) came with the member ceiling, refined to the model's
# spawnWord (1047 to 1049, 476 to 478 substantive).
# The send gate's reach decision and its allowlist search (may_reach) came with
# their refinement (1049 to 1050, 478 to 479 substantive).
# Each workbench's identity and its forge-credential hosts (grant_cred,
# cred_granted, normal_host) came with their refinement (1050 to 1053, 479 to
# 482 substantive).
# The consent strip's answer rules (rule::answer) came with their refinement
# (1053 to 1060, 482 to 489 substantive).
# Step 3 of the signal-delivery migration deleted the signal sets, their error
# type and the classification helpers, and retired the four crates that
# mirrored them (signal, signal_error, process_signal_set_bits,
# process_signal_set_groups): 1060 to 1039 proven, 489 to 479 substantive.
# Beside those, deleting the ELF loader's dead trees (dynlink, embedded,
# reloc, stack, symbol and eleven more, with the loader's own unused load,
# dynamic and section paths) retired the bindings of 21 functions with them:
# in_range and is_supported from the elf crate, and the whole apply_range,
# core_section, elf_dynlink_info_state, elf_loader_image_dynamic,
# elf_stack_layout_layout_info, elf_symbol_resolver_resolved and
# registry_version crates. The elf crate now extracts the loader's live
# relocation bound, covers, in their place, one function proven.
# boot_memory was deleted when asid_store took over its handoff-time writes,
# and the align crate's boot_align_up and boot_align_down went with its
# helpers. With the modules regenerated for kernel-full's source, measured on
# the tree that holds both: 1039 to 1019 proven, 479 to 473 substantive.
FLOOR = 1019
GAP_CEILING = 0
# Functions carrying a property beyond "this wrapper is its method". That
# wrapper theorem is real, and it is what ties a manifest entry to the method a
# theorem talks about, but on its own it says nothing about behaviour. Counting
# the two together would be the inflation this file exists to stop.
SUBSTANTIVE_FLOOR = 473
