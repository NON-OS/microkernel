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

//! TCO watchdog control: `enable` clears the halt bit and reloads,
//! `disable` sets it, `kick` reloads the timer and records the time, plus
//! the enabled and timeout accessors.

use super::constants::{TCO1_CNT, TCO_RLD};
use super::detect::detect_tco_watchdog;
use super::state::{ENABLED, LAST_KICK, TIMEOUT_MS};
use crate::arch::x86_64::port::{inw, outb, outw};
use core::sync::atomic::Ordering;

pub fn enable() {
    if detect_tco_watchdog() {
        // SAFETY: TCO1_CNT and TCO_RLD are the TCO registers of the chipset,
        // present once detect_tco_watchdog found the block; clearing
        // TCO_TMR_HLT starts the timer and the reload restarts its count.
        // Port I/O touches no memory.
        unsafe {
            let cnt = inw(TCO1_CNT);
            outw(TCO1_CNT, cnt & !0x0800);
            outb(TCO_RLD, 0x01);
        }
        ENABLED.store(true, Ordering::SeqCst);
        kick();
    }
}

pub fn disable() {
    if ENABLED.load(Ordering::Relaxed) {
        // SAFETY: the TCO block found by enable; setting TCO_TMR_HLT stops
        // the timer. Port I/O touches no memory.
        unsafe {
            let cnt = inw(TCO1_CNT);
            outw(TCO1_CNT, cnt | 0x0800);
        }
        ENABLED.store(false, Ordering::SeqCst);
    }
}

pub fn kick() {
    if ENABLED.load(Ordering::Relaxed) {
        // SAFETY: the TCO block found by enable; a write to TCO_RLD only
        // restarts the countdown. Port I/O touches no memory.
        unsafe {
            outb(TCO_RLD, 0x01);
        }
        LAST_KICK.store(crate::sys::clock::unix_ms(), Ordering::Relaxed);
    }
}

pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_timeout(ms: u64) {
    TIMEOUT_MS.store(ms, Ordering::Relaxed);
}
pub fn get_timeout() -> u64 {
    TIMEOUT_MS.load(Ordering::Relaxed)
}
