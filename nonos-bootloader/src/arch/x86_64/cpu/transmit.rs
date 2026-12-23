// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The wait for a serial port to take its next byte, bounded. A port with no
//! UART reads all ones, which says empty. One that never says empty costs
//! the whole bound once; after that it is looked at once a byte, until it
//! says empty again. Pure, so the host proofs mount it as it is.

use core::hint::spin_loop;
use core::sync::atomic::{AtomicBool, Ordering};

/// How often a port is asked before it counts as stuck.
pub const TRIES: u32 = 100_000;

pub struct Transmitter {
    stuck: AtomicBool,
}

impl Transmitter {
    pub const fn new() -> Self {
        Self { stuck: AtomicBool::new(false) }
    }

    /// Wait until `empty` says the port takes a byte, or the bound is out.
    pub fn wait(&self, mut empty: impl FnMut() -> bool) {
        let tries = if self.stuck.load(Ordering::Relaxed) { 1 } else { TRIES };
        for _ in 0..tries {
            if empty() {
                self.stuck.store(false, Ordering::Relaxed);
                return;
            }
            spin_loop();
        }
        self.stuck.store(true, Ordering::Relaxed);
    }
}
