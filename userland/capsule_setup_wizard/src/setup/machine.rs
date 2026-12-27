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
 * The machine as the kernel describes it to the Terminal and the process
 * manager: the header of a process listing that asks for one entry. Setup
 * reads the memory of this machine and how this boot was started from it.
 */

use core::mem::size_of;

use nonos_libc::procstat_header::{
    BOOT_DMA_UNCONFINED, BOOT_INSTALL_REQUESTED, BOOT_KEEPS_NOTHING, BOOT_NETWORK_OFF,
    BOOT_PROFILE_AIR_GAPPED, BOOT_PROFILE_RECOVERY, BOOT_PROFILE_SAFE, BOOT_WIFI_OFF,
};
use nonos_libc::{slice::bytes::proc_stat_into, ProcStatEntry, ProcStatHeader};

const LEN: usize = size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>();

/* None when the kernel would not say. */
pub fn header() -> Option<ProcStatHeader> {
    let mut buf = [0u8; LEN];
    if proc_stat_into(&mut buf[..]) < 0 {
        return None;
    }
    // SAFETY: `buf` is at least a header long and the kernel wrote one at
    // its start; read unaligned, and every field is an integer.
    Some(unsafe { core::ptr::read_unaligned(buf.as_ptr() as *const ProcStatHeader) })
}

/* The boot menu "Install NONOS" entry started this boot. */
pub fn install_boot() -> bool {
    header().is_some_and(|h| h.boot_flags & BOOT_INSTALL_REQUESTED != 0)
}

/* Kernel setup keeps nothing on a disk: the kernel starts no installer. */
pub fn keeps_nothing_boot() -> bool {
    header().is_some_and(|h| h.boot_flags & BOOT_KEEPS_NOTHING != 0)
}

/* Air-Gapped, Safe Mode or Recovery: the kernel starts no network at all. */
pub fn network_off_boot() -> bool {
    let off = BOOT_PROFILE_AIR_GAPPED | BOOT_PROFILE_SAFE | BOOT_PROFILE_RECOVERY;
    header().is_some_and(|h| h.boot_flags & off != 0)
}

/* Safe Mode: no optional app starts, whatever the Apps step says. */
pub fn safe_boot() -> bool {
    header().is_some_and(|h| h.boot_flags & BOOT_PROFILE_SAFE != 0)
}

/* Devices are claimed with DMA protection off: only one disk and one display
 * controller may be claimed, so no USB, network, Wi-Fi or sound driver runs
 * (src/hardware/broker/confine/unconfined_rule.rs). */
pub fn dma_off_boot() -> bool {
    header().is_some_and(|h| h.boot_flags & BOOT_DMA_UNCONFINED != 0)
}

/* Why no Wi-Fi driver may be running before any driver is asked. */
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoWifi {
    /* Air-Gapped, Safe Mode or Recovery. */
    Profile,
    /* Kernel setup has Network set to Off. */
    SetupOff,
    /* DMA protection is off: no network card may be claimed. */
    DmaOff,
    /* Kernel setup has Network set to Wired only. */
    WiredOnly,
    /* Nothing this boot chose: no driver for the chip, or it did not start. */
    Driver,
}

/* The cause the boot flags give, the one that stops most first. */
pub const fn no_wifi_of(flags: u32) -> NoWifi {
    let profile = BOOT_PROFILE_AIR_GAPPED | BOOT_PROFILE_SAFE | BOOT_PROFILE_RECOVERY;
    if flags & profile != 0 {
        NoWifi::Profile
    } else if flags & BOOT_NETWORK_OFF != 0 {
        NoWifi::SetupOff
    } else if flags & BOOT_DMA_UNCONFINED != 0 {
        NoWifi::DmaOff
    } else if flags & BOOT_WIFI_OFF != 0 {
        NoWifi::WiredOnly
    } else {
        NoWifi::Driver
    }
}

pub fn no_wifi() -> NoWifi {
    no_wifi_of(header().map_or(0, |h| h.boot_flags))
}
