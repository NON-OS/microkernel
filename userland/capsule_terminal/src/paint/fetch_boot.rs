/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

/* The "os" row of the splash: NONOS and the boot profile chosen in the menu. */

use core::mem::size_of;

use nonos_libc::procstat_header::{
    BOOT_PROFILE_AIR_GAPPED, BOOT_PROFILE_HARDENED, BOOT_PROFILE_RECOVERY, BOOT_PROFILE_SAFE,
};
use nonos_libc::{slice::bytes::proc_stat_into, ProcStatEntry, ProcStatHeader};

const LEN: usize = size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>();

pub fn os_line() -> &'static str {
    let mut buf = [0u8; LEN];
    if proc_stat_into(&mut buf[..]) < 0 {
        return "NONOS";
    }
    // SAFETY: `buf` is at least a header long and the kernel wrote one at
    // its start; read unaligned, and every field is an integer.
    let h = unsafe { core::ptr::read_unaligned(buf.as_ptr() as *const ProcStatHeader) };
    let f = h.boot_flags;
    if f & BOOT_PROFILE_RECOVERY != 0 {
        "NONOS, Recovery boot: no network"
    } else if f & BOOT_PROFILE_SAFE != 0 {
        "NONOS, Safe Mode: no network, no audio"
    } else if f & BOOT_PROFILE_AIR_GAPPED != 0 {
        "NONOS, Air-Gapped: no network runs"
    } else if f & BOOT_PROFILE_HARDENED != 0 {
        "NONOS, Hardened boot"
    } else {
        "NONOS, Standard boot"
    }
}
