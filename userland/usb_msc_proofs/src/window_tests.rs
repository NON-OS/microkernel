// NONOS Operating System (AGPL-3.0-or-later)
//! The driver's call window (xhci/window.rs) as it ships, on the test clock:
//! a call waits at most what the open window has left and never past its
//! own timeout, a window opened inside another has time of its own and
//! gives the outer one back when it closes, and with none open a call
//! waits its own timeout. The scripted controller keeps a copy per test
//! thread; this is the one the capsule runs.

#[path = "../../capsule_driver_usb_msc/src/xhci/window.rs"]
mod window;
use crate::xhci::window_rule;

use crate::clock::advance;
use window::{left_ms, room_ms, Bound, Window};

/// One test: the window is a static of the driver's, and tests run side by
/// side.
#[test]
fn a_window_bounds_each_call_and_one_inside_it_has_time_of_its_own() {
    assert_eq!(left_ms(12_000), 12_000, "none open: the call's own timeout");
    let step = Window::open(6_000);
    assert_eq!((left_ms(12_000), left_ms(100)), (6_000, 100));
    advance(5_000);
    assert_eq!(left_ms(12_000), 1_000);
    {
        let _reset = Window::open(8_000);
        assert_eq!(left_ms(12_000), 8_000, "a reset after a timeout has time of its own");
        advance(8_000);
        assert_eq!(left_ms(12_000), 0, "and is spent in turn");
    }
    assert_eq!(left_ms(12_000), 0, "the step's window is back, and spent");
    drop(step);
    assert_eq!(left_ms(12_000), 12_000);
    {
        let _long = Window::open(u64::MAX);
        assert!(left_ms(u64::MAX) < u64::MAX, "no window reads as none open");
    }
    // A request's hard end: no window in it outlasts it, a reset's own
    // included, and what is left of it is what work may be begun with.
    assert_eq!(room_ms(8_000), 8_000, "no hard end: all of it");
    let now = crate::clock::at();
    let request = Bound::until(now + 30_000);
    let window = Window::open(18_000);
    advance(17_000);
    {
        let _reset = Window::open(8_000);
        assert_eq!(left_ms(12_000), 8_000, "13 s of the request left: the reset whole");
    }
    advance(6_000);
    assert_eq!(room_ms(8_000), 7_000, "7 s left: a reset no longer fits");
    {
        let _reset = Window::open(8_000);
        assert_eq!(left_ms(12_000), 7_000, "and one opened ends with the request");
    }
    drop(window);
    drop(request);
    assert_eq!(room_ms(8_000), 8_000, "the request answered: no hard end");
}
