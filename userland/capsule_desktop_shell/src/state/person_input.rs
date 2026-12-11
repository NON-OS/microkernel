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

//! What the shell is handling, as a one-time token for one focus grant. It
//! arms a press while it handles a key, button or touch the input router
//! delivered past the lock and the attention screen, and a request while it
//! handles another process open-with or launch; either is disarmed when
//! that handling ends, and the first grant sent while it is armed uses it up
//! (wm_client::focus_grant). The grant of a press is held by the window manager
//! as it is; a request only on the pass of the focus holder (OP_FOCUS_PASS), so
//! a background app open-with never takes focus.

use core::sync::atomic::{AtomicU32, AtomicU8, Ordering};

const NONE: u8 = 0;
const PRESS: u8 = 1;
const REQUEST: u8 = 2;

static ARMED: AtomicU8 = AtomicU8::new(NONE);
/// The pid whose request armed it, while REQUEST is armed.
static REQUESTER: AtomicU32 = AtomicU32::new(0);

/// What armed the token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// A person press the shell itself handled.
    Press,
    /// The open-with or launch this pid asked for.
    Request(u32),
}

/// The shell starts handling the press of a person.
pub fn press_begins() {
    ARMED.store(PRESS, Ordering::Relaxed);
}

/// The shell starts handling `requester` request for an open; the window
/// manager holds its grant only when `requester` passed and holds focus.
pub fn request_begins(requester: u32) {
    REQUESTER.store(requester, Ordering::Relaxed);
    ARMED.store(REQUEST, Ordering::Relaxed);
}

/// The handling ended; anything it did not grant is gone.
pub fn ends() {
    ARMED.store(NONE, Ordering::Relaxed);
}

/// Use the token for one grant: its cause once, inside the handling, and
/// None until the next one.
pub fn take() -> Option<Cause> {
    match ARMED.swap(NONE, Ordering::Relaxed) {
        PRESS => Some(Cause::Press),
        REQUEST => Some(Cause::Request(REQUESTER.load(Ordering::Relaxed))),
        _ => None,
    }
}
