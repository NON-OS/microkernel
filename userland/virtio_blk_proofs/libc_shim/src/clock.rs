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

//! The boot uptime clock, per test thread: it starts at zero, moves only
//! when a wait or a sleep takes time, and can be made to fail.

use std::cell::{Cell, RefCell};

type Idle = Box<dyn FnMut()>;

thread_local! {
    static NOW: Cell<u64> = const { Cell::new(0) };
    static BROKEN: Cell<bool> = const { Cell::new(false) };
    static IDLES: Cell<u64> = const { Cell::new(0) };
    static ON_IDLE: RefCell<Option<Idle>> = const { RefCell::new(None) };
}

/// Milliseconds since boot, or -1 while the clock is broken.
pub fn mk_uptime_ms() -> i64 {
    if BROKEN.with(Cell::get) {
        return -1;
    }
    NOW.with(Cell::get) as i64
}

/// A sleep takes exactly the time asked; a device a test scripts may act
/// in it (`on_idle`), as one polled for completes between two looks.
pub fn mk_idle_ms(ms: u64) -> i64 {
    advance(ms);
    IDLES.with(|n| n.set(n.get() + 1));
    let hook = ON_IDLE.with(|h| h.borrow_mut().take());
    if let Some(mut hook) = hook {
        hook();
        ON_IDLE.with(|h| *h.borrow_mut() = Some(hook));
    }
    0
}

/// Run `hook` at each sleep from now on.
pub fn on_idle(hook: impl FnMut() + 'static) {
    ON_IDLE.with(|h| *h.borrow_mut() = Some(Box::new(hook)));
}

/// How many sleeps were taken.
pub fn idles() -> u64 {
    IDLES.with(Cell::get)
}

pub fn now() -> u64 {
    NOW.with(Cell::get)
}

pub fn advance(ms: u64) {
    NOW.with(|n| n.set(n.get().saturating_add(ms)));
}

/// From now on every uptime read fails (or, with `false`, reads again).
pub fn break_clock(broken: bool) {
    BROKEN.with(|b| b.set(broken));
}
