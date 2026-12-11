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

//! NKA-2026-018 checks for CPU protection during x86_64 boot.

#[path = "../../../src/memory/mmu/types/protection.rs"]
mod protection;

use protection::ProtectionFlags;

const BOOT: &str = include_str!("../../../src/kernel_core/init/entry/microkernel_init.rs");

#[test]
fn cpu_protection_is_checked_before_device_and_process_setup() {
    let body = BOOT.split_once("pub fn microkernel_init").unwrap().1;
    let framebuffer = body.find("init_arch_framebuffer(handoff);").unwrap();
    let routing = body.find("init_device_routing();").unwrap();
    assert!(body[framebuffer..routing].contains("enforce_cpu_protection(handoff);"));
}

#[test]
fn release_requires_smep_and_smap_but_never_umip() {
    let rows = [
        (false, false, Some("SMEP and SMAP are required")),
        (false, true, Some("SMEP is required")),
        (true, false, Some("SMAP is required")),
        (true, true, None),
    ];
    for (smep_enabled, smap_enabled, refusal) in rows {
        for umip_enabled in [false, true] {
            let mut flags = ProtectionFlags::new();
            flags.smep_enabled = smep_enabled;
            flags.smap_enabled = smap_enabled;
            flags.umip_enabled = umip_enabled;
            flags.nx_enabled = true;
            flags.wp_enabled = true;
            assert!(!flags.pge_enabled);
            assert_eq!(flags.is_fully_protected(), smep_enabled && smap_enabled);
            assert_eq!(flags.release_boot_refusal(true), refusal);
            assert_eq!(flags.release_boot_refusal(false), None);
        }
    }
}
