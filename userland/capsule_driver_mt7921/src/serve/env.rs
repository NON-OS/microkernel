/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The surroundings of the station: the uptime clock and the kernel
//! randomness (`CryptoRandom`), from which every SNonce, SAE secret and
//! per-network address is drawn.

use nonos_wifi_core::softmac::Env;

pub struct Kernel;

impl Env for Kernel {
    fn now_ms(&self) -> u64 {
        crate::clock::now_ms()
    }

    fn random(&mut self, out: &mut [u8]) -> bool {
        nonos_libc::random_fill(&mut out[..]) == out.len() as i64
    }

    fn low_battery(&self) -> bool {
        nonos_libc::on_low_battery()
    }
}

/// Which process owns net.core now, asked on each link request so a
/// restarted net.core is followed and none admits nobody.
pub fn net_core_pid() -> Option<u32> {
    const NET_CORE: &[u8] = b"net.core";
    let mut pid = 0u32;
    let found = nonos_libc::slice::service::service_lookup_into(NET_CORE, None, Some(&mut pid));
    (found >= 0 && pid != 0).then_some(pid)
}
