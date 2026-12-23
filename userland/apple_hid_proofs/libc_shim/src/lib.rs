// NONOS Operating System (AGPL-3.0-or-later)
//! What the driver files take from `nonos_libc`: events, clock and idle as
//! the USB keyboard proofs fake them, console lines a test reads back, and
//! MkAppleHidRead run through the handler of the kernel. All per thread.

mod lines;
mod read;

pub use lines::take_lines;
pub use read::{mk_apple_hid_read, serve_as};
pub use usb_shim::{
    advance_ms, mk_uptime_ms, take_posted, InputEvent, INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP,
};

pub mod slice {
    pub use usb_shim::slice::surface;
    pub mod bytes {
        pub use crate::lines::debug_line;
    }
}

/// A fresh thread: nothing posted or said, the clock at zero, and the
/// caller the driver itself.
pub fn reset() {
    usb_shim::reset();
    let _ = take_lines();
    serve_as(read::DRIVER);
}
