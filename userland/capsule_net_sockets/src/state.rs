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

//! Service ports net.sockets uses: net.tcp, net.udp and net.dns must be found;
//! net.nym is optional and looked up again on use.

use core::sync::atomic::{AtomicU32, Ordering};

use nonos_libc::slice::service::service_lookup_into;

static TCP: AtomicU32 = AtomicU32::new(0);
/// The process serving net.tcp: the only sender whose doorbell is taken.
static CORE: AtomicU32 = AtomicU32::new(0);
static UDP: AtomicU32 = AtomicU32::new(0);
static NYM: AtomicU32 = AtomicU32::new(0);
static DNS: AtomicU32 = AtomicU32::new(0);

pub fn tcp() -> u32 {
    TCP.load(Ordering::Acquire)
}

/// The pid of the process serving net.tcp (net.core), 0 before discovery.
pub fn core_pid() -> u32 {
    CORE.load(Ordering::Acquire)
}

/// Whether `sender` serves net.tcp now. The pid was kept from discovery,
/// so the doorbells of a net.core that restarted were dropped and every
/// watcher waited out its own timeout: a sender other than the pid kept is
/// asked of the registry, and followed when it serves net.tcp.
pub fn is_core(sender: u32) -> bool {
    let kept = core_pid();
    let now = || lookup(b"net.tcp").ok().map(|(_, pid)| pid);
    match follows(sender, kept, now) {
        Some(pid) => {
            CORE.store(pid, Ordering::Release);
            true
        }
        None => false,
    }
}

/// The net.core pid to keep when `sender` sent a doorbell: `kept` when it
/// is the sender, else the pid serving net.tcp `now` when that is the
/// sender; `None` when the sender is not net.core.
pub fn follows(sender: u32, kept: u32, now: impl FnOnce() -> Option<u32>) -> Option<u32> {
    if sender == 0 {
        return None;
    }
    if sender == kept {
        return Some(kept);
    }
    now().filter(|&pid| pid == sender)
}

pub fn udp() -> u32 {
    UDP.load(Ordering::Acquire)
}

pub fn nym() -> u32 {
    let port = NYM.load(Ordering::Acquire);
    if port != 0 {
        return port;
    }
    let port = lookup(b"net.nym").map_or(0, |(port, _)| port);
    if port != 0 {
        NYM.store(port, Ordering::Release);
    }
    port
}

pub fn dns() -> u32 {
    DNS.load(Ordering::Acquire)
}

/// Find the transports this service sits on: true once TCP, UDP and DNS
/// all answer; the mixnet is optional and looked for again on use.
pub fn discover() -> bool {
    let (Ok((tcp, core)), Ok((udp, _)), Ok((dns, _))) =
        (lookup(b"net.tcp"), lookup(b"net.udp"), lookup(b"net.dns"))
    else {
        return false;
    };
    TCP.store(tcp, Ordering::Release);
    CORE.store(core, Ordering::Release);
    UDP.store(udp, Ordering::Release);
    DNS.store(dns, Ordering::Release);
    NYM.store(lookup(b"net.nym").map_or(0, |(port, _)| port), Ordering::Release);
    true
}

/// The port a service is registered on, and the pid serving it.
fn lookup(name: &[u8]) -> Result<(u32, u32), ()> {
    let mut port = 0u32;
    let mut pid = 0u32;
    if service_lookup_into(name, Some(&mut port), Some(&mut pid)) != 0 || port == 0 {
        return Err(());
    }
    Ok((port, pid))
}
