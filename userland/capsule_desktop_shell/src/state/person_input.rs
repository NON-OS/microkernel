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

//! The press of a person, as a one-time token. The shell arms it while it handles
//! a key, button or touch the input router delivered past the lock and the
//! attention screen, and disarms it when that handling ends. The first focus
//! grant sent while it is armed uses it up (wm_client::focus_grant), so one
//! press grants at most one app, the one that press opened. A request from
//! another process (open-with, the launch of a Terminal) is handled outside any
//! press and finds it disarmed: no window of time carries a press over.

use core::sync::atomic::{AtomicBool, Ordering};

static ARMED: AtomicBool = AtomicBool::new(false);

/// The shell starts handling the press of a person.
pub fn press_begins() {
    ARMED.store(true, Ordering::Relaxed);
}

/// The press is handled; anything it did not grant is gone.
pub fn press_ends() {
    ARMED.store(false, Ordering::Relaxed);
}

/// Use the press for one grant: true once, inside a press, and never again
/// until the next one.
pub fn take() -> bool {
    ARMED.swap(false, Ordering::Relaxed)
}
