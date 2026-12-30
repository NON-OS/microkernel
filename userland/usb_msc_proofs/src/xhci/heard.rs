// NONOS Operating System (AGPL-3.0-or-later)
//! The driver's record of whether driver.xhci0 answered (xhci/heard.rs),
//! on the driver's own rule (heard_rule.rs), kept per test thread so tests
//! running side by side do not share it.

use std::cell::Cell;

#[path = "../../../capsule_driver_usb_msc/src/xhci/heard_rule.rs"]
pub mod heard_rule;

thread_local! {
    static UNANSWERED: Cell<bool> = const { Cell::new(false) };
}

pub fn heard(answered: bool, waited: u64) {
    UNANSWERED.with(|u| u.set(heard_rule::after(u.get(), answered, waited)));
}

pub fn unanswered() -> bool {
    UNANSWERED.with(Cell::get)
}
