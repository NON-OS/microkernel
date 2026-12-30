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

//! How long a call to net.anon waits, and the sentence on the run's terminal
//! when it gets no answer. A stream through Tor or the mixnet may take long
//! to open, so the wait is generous; with none, a net.anon that never
//! answered held the program for good, its window still and silent.

use core::sync::atomic::{AtomicBool, Ordering};

/// A call to net.anon, a grant, a stream opened, sent on or read.
pub const ANON_WAIT_MS: u64 = 30_000;

const E_TIMEDOUT: i64 = -110;
const NO_ANSWER: &[u8] = b"net.anon did not answer in 30 s: the connection was given up\n";

/// A miss has been said, and no answer came since.
static SAID: AtomicBool = AtomicBool::new(false);

/// A call came back with `rc`: one with no answer in time is said, once
/// until net.anon answers again, where the person running the program
/// reads it (routed/said.rs).
pub fn heard(rc: i64) {
    if rc != E_TIMEDOUT {
        SAID.store(false, Ordering::Relaxed);
        return;
    }
    if SAID.swap(true, Ordering::Relaxed) {
        return;
    }
    if crate::linux::console::attached() {
        crate::linux::console::say(NO_ANSWER);
    } else {
        crate::linux::say::say(NO_ANSWER);
    }
}
