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
//! The process table read here is the one the kernel writes: the header
//! and the entry size and every offset this crate reads, against the
//! the structures of kernel mounted whole, and a table written through them
//! reads back field for field.

#[path = "../../../src/syscall/microkernel/procstat_entry.rs"]
mod entry;
#[path = "../../../src/syscall/microkernel/procstat_header.rs"]
mod header;
#[path = "../../libc/src/procstat_header.rs"]
pub mod libc_header;

// The rule of the kernel for values that cross its typed user copies; the kernel
// records included here implement it with `plain!`.
#[path = "../../../src/usercopy/value_rules.rs"]
mod value_rules;
mod usercopy {
    pub use super::value_rules::Plain;
}

use core::mem::{offset_of, size_of};

mod common;

use city_sense::procstat::{parse, ENTRY_LEN, HEADER_LEN, VERSION};
use common::table;
use entry::ProcStatEntry;
use header::ProcStatHeader;

#[test]
fn the_sizes_and_offsets_are_the_kernels() {
    assert_eq!(size_of::<ProcStatHeader>(), HEADER_LEN);
    assert_eq!(size_of::<ProcStatEntry>(), ENTRY_LEN);
    assert_eq!(header::PROC_STAT_VERSION, VERSION);
    let h = [
        (offset_of!(ProcStatHeader, total_ticks), 0),
        (offset_of!(ProcStatHeader, count), 8),
        (offset_of!(ProcStatHeader, version), 12),
        (offset_of!(ProcStatHeader, mem_total_kb), 16),
        (offset_of!(ProcStatHeader, mem_free_kb), 56),
        (offset_of!(ProcStatHeader, cpus_online), 128),
        (offset_of!(ProcStatHeader, user_ticks), 136),
        (offset_of!(ProcStatHeader, kernel_ticks), 144),
    ];
    let e = [
        (offset_of!(ProcStatEntry, pid), 0),
        (offset_of!(ProcStatEntry, state), 4),
        (offset_of!(ProcStatEntry, name_len), 5),
        (offset_of!(ProcStatEntry, caps), 16),
        (offset_of!(ProcStatEntry, mem_kb), 24),
        (offset_of!(ProcStatEntry, name), 40),
    ];
    for (got, want) in h.iter().chain(e.iter()) {
        assert_eq!(got, want);
    }
}

#[test]
fn a_table_reads_back_field_for_field() {
    let snap =
        parse(&table(500, 120, &[(1, 2, "init", 0x19), (7, 3, "compositor", 0x1819)])).unwrap();
    assert_eq!(
        (snap.total_ticks, snap.busy_ticks, snap.mem_total_kb, snap.mem_free_kb),
        (500, 120, 1000, 400)
    );
    let got: Vec<_> =
        snap.procs.iter().map(|p| (p.pid, p.state, p.name.as_str(), p.caps)).collect();
    assert_eq!(got, [(1, 2, "init", 0x19), (7, 3, "compositor", 0x1819)]);
}

#[test]
fn a_short_or_old_table_is_not_read() {
    let t = table(1, 0, &[(1, 2, "a", 0)]);
    assert!(parse(&t[..HEADER_LEN - 1]).is_none());
    let mut old = t.clone();
    old[12..16].copy_from_slice(&3u32.to_ne_bytes());
    assert!(parse(&old).is_none());
    assert_eq!(
        parse(&t[..HEADER_LEN + ENTRY_LEN - 1]).unwrap().procs.len(),
        0,
        "a cut entry is not read"
    );
}

#[test]
fn the_boot_words_flags_are_single_bits_that_never_overlap() {
    let flags = [
        header::BOOT_INSTALL_REQUESTED,
        header::BOOT_PROFILE_HARDENED,
        header::BOOT_PROFILE_SAFE,
        header::BOOT_PROFILE_AIR_GAPPED,
        header::BOOT_PROFILE_RECOVERY,
        header::BOOT_DMA_UNCONFINED,
        header::BOOT_GROUPS_SHARED,
        header::BOOT_DMA_ALLOWLIST,
        header::BOOT_KEEPS_NOTHING,
        header::BOOT_DISK_MISSING,
        header::BOOT_NETWORK_OFF,
        header::BOOT_WIFI_OFF,
    ];
    assert!(flags.iter().all(|f| f.count_ones() == 1));
    assert_eq!(flags.iter().fold(0, |a, f| a | f).count_ones() as usize, flags.len());
    assert_eq!(header::BOOT_DMA_UNCONFINED, 1 << 5);
    assert_eq!(header::BOOT_DMA_ALLOWLIST, 1 << 7);
    assert_eq!(header::BOOT_DMA_UNCONFINED, libc_header::BOOT_DMA_UNCONFINED);
    assert_eq!(header::BOOT_DMA_ALLOWLIST, libc_header::BOOT_DMA_ALLOWLIST);
    assert_eq!(header::BOOT_DISK_MISSING, libc_header::BOOT_DISK_MISSING);
    assert_eq!(header::BOOT_KEEPS_NOTHING, libc_header::BOOT_KEEPS_NOTHING);
    assert_eq!(header::BOOT_NETWORK_OFF, libc_header::BOOT_NETWORK_OFF);
    assert_eq!(header::BOOT_WIFI_OFF, libc_header::BOOT_WIFI_OFF);
    assert_eq!(size_of::<libc_header::ProcStatHeader>(), HEADER_LEN);
    assert_eq!(
        offset_of!(ProcStatHeader, boot_flags),
        offset_of!(libc_header::ProcStatHeader, boot_flags)
    );
}

#[test]
fn kernel_setup_network_sets_one_bit_for_off_and_one_for_wired_only() {
    use header::setup_network_bits as bits;
    assert_eq!(bits(false, false), header::BOOT_NETWORK_OFF, "Off");
    assert_eq!(bits(false, true), header::BOOT_NETWORK_OFF, "Off, whatever Wi-Fi reads");
    assert_eq!(bits(true, false), header::BOOT_WIFI_OFF, "Wired only");
    assert_eq!(bits(true, true), 0, "Wired and Wi-Fi");
}
