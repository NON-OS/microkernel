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

//! Asking net.ip again for this machine's address. It was read once at
//! start, and a new lease that brought another address left every
//! connection opened after it sending from the old one, with a checksum no
//! peer accepts, until a reboot. Every READDRESS_MS the address is asked
//! for, and what is opened from then on uses it. Connections opened from the
//! old address have no way through and end on their own timeouts.

use core::sync::atomic::{AtomicU64, Ordering};

use crate::ip_client::read_ipv4;
use crate::state::{ip_port, local_ip, set_local_ip};

const READDRESS_MS: u64 = 2_000;

static ASKED_MS: AtomicU64 = AtomicU64::new(0);

pub fn check(now: u64) {
    let asked = ASKED_MS.load(Ordering::Relaxed);
    if now >= asked && now - asked < READDRESS_MS {
        return;
    }
    ASKED_MS.store(now, Ordering::Relaxed);
    let Ok(ip) = read_ipv4(ip_port()) else { return };
    if ip != [0, 0, 0, 0] && ip != local_ip() {
        set_local_ip(ip);
    }
}
