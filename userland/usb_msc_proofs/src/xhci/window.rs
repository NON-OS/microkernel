// NONOS Operating System (AGPL-3.0-or-later)
//! The driver's call window (its xhci/window.rs), on its own arithmetic
//! (window_rule.rs), kept per test thread so
//! tests running side by side do not share one, and the time each call to
//! the scripted controller spends under it.

use std::cell::Cell;

use super::device::device;
use crate::clock::{advance, now_ms};
use crate::protocol::{E_IO, E_TIMEDOUT};

/// What a call the device answers costs.
const CALL_MS: u64 = 1;
/// How long driver.xhci0 waits on a transfer the device never completes.
pub const XHCI_GIVES_UP_MS: u64 = 5_000;

#[path = "../../../capsule_driver_usb_msc/src/xhci/window_rule.rs"]
pub mod window_rule;
use window_rule::{room, window_end, NONE};

thread_local! {
    static END_MS: Cell<u64> = const { Cell::new(NONE) };
    static HARD_MS: Cell<u64> = const { Cell::new(NONE) };
}

pub struct Bound {
    outer: u64,
}

impl Bound {
    pub fn until(end: u64) -> Self {
        Self { outer: HARD_MS.with(|h| h.replace(end)) }
    }
}

impl Drop for Bound {
    fn drop(&mut self) {
        HARD_MS.with(|h| h.set(self.outer));
    }
}

pub fn room_ms(cap: u64) -> u64 {
    now_ms().map_or(0, |now| room(now, HARD_MS.with(Cell::get), cap))
}

pub struct Window {
    outer: u64,
}

impl Window {
    pub fn open(ms: u64) -> Self {
        let hard = HARD_MS.with(Cell::get);
        let end = now_ms().map_or(0, |t| window_end(t, ms, hard));
        Self { outer: END_MS.with(|e| e.replace(end)) }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        END_MS.with(|e| e.set(self.outer));
    }
}

pub fn left_ms(cap: u64) -> u64 {
    let end = END_MS.with(Cell::get);
    if end == NONE {
        return cap;
    }
    now_ms().map_or(0, |now| end.saturating_sub(now)).min(cap)
}

/// A call that takes `ms` of the controller's time: all of it, or what the
/// open window has left, and then it fails `E_TIMEDOUT` as the driver's own
/// call does.
fn spend(ms: u64) -> Result<(), i32> {
    let left = left_ms(ms);
    advance(left);
    if left < ms {
        Err(E_TIMEDOUT)
    } else {
        Ok(())
    }
}

/// What the next call costs, and whether the device answers it.
pub(super) fn cost() -> (u64, bool) {
    device(|d| d.silent_ms.map_or((d.call_ms.max(CALL_MS), true), |ms| (ms, false)))
}

/// One transfer to the stick: a call, unless the stick is out by now
/// (`Device::pull_after`), when it fails at once as driver.xhci0 fails a
/// transfer to a device gone from its port.
pub fn transfer() -> Result<(), i32> {
    if pulled() {
        return spend(CALL_MS).and(Err(E_IO));
    }
    call()
}

fn pulled() -> bool {
    super::setup(|d| match d.pull_after {
        Some(0) => true,
        Some(n) => {
            d.pull_after = Some(n - 1);
            false
        }
        None => false,
    })
}

/// One call to a device that answers, unless it has gone silent.
pub fn call() -> Result<(), i32> {
    let (ms, answered) = cost();
    // As xhci/call.rs hears driver.xhci0: a reply, or none in what the
    // call could wait.
    super::heard::heard(answered || ms <= left_ms(ms), left_ms(ms));
    spend(ms).and(if answered { Ok(()) } else { Err(E_IO) })
}

/// A transfer the device never completes, which driver.xhci0 answers
/// `E_IO` once it gives up.
pub fn never_completes() -> Result<usize, i32> {
    spend(XHCI_GIVES_UP_MS).and(Err(E_IO))
}
