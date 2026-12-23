// NONOS Operating System (AGPL-3.0-or-later)
//! MkAppleHidRead: the buffer of the driver is the memory its process may
//! write, and the handler of the kernel answers.

use std::cell::Cell;

use apple_proofs::hid_call::{apple_hid_read::sys_apple_hid_read, user};

pub const DRIVER: &str = "driver.apple_hid0";
const AT: u64 = 0x5000_0000;

thread_local! {
    static SERVES: Cell<&'static str> = const { Cell::new(DRIVER) };
}

/// The endpoint the caller serves from now on.
pub fn serve_as(name: &'static str) {
    SERVES.with(|s| s.set(name));
}

pub fn mk_apple_hid_read(out: *mut u8, out_len: usize) -> i64 {
    user::caller(SERVES.with(Cell::get), AT, out_len);
    let n = sys_apple_hid_read(AT, out_len as u64);
    if n > 0 {
        let took = user::memory();
        // SAFETY: `out` is `out_len` bytes of the driver, live for the call,
        // and `took` is as many bytes of another allocation.
        unsafe { std::ptr::copy_nonoverlapping(took.as_ptr(), out, out_len) };
    }
    n
}
