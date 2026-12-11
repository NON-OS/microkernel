//! Stack walking on NONOS, for a program built with panic=unwind: the
//! `unwinding` crate `_Unwind_Backtrace` steps from frame to frame by the
//! image .eh_frame_hdr, the table the PAL hands it at start
//! (std sys/pal/nonos/unwind.rs). A program built with panic=abort has no
//! such table and takes the empty walk (noop.rs), so its backtraces say they
//! are unsupported rather than show a wrong one.
//!
//! The C types are spelled in Rust: the target has no libc crate types
//! (it is `target_os = "none"`), which is why libunwind.rs is not used.

use core::ffi::{c_int, c_void};

#[repr(C)]
struct Context {
    _private: [u8; 0],
}

// The reasons a step answers, as the Itanium ABI numbers them.
const NO_REASON: c_int = 0;
const END_OF_STACK: c_int = 5;

type TraceFn = extern "C" fn(ctx: *mut Context, arg: *mut c_void) -> c_int;

unsafe extern "C-unwind" {
    fn _Unwind_Backtrace(trace: TraceFn, arg: *mut c_void) -> c_int;
}
unsafe extern "C" {
    fn _Unwind_GetIP(ctx: *mut Context) -> usize;
    fn _Unwind_GetCFA(ctx: *mut Context) -> usize;
}

#[derive(Clone)]
pub struct Frame {
    ip: usize,
    sp: usize,
}

impl Frame {
    pub fn ip(&self) -> *mut c_void {
        self.ip as *mut c_void
    }

    pub fn sp(&self) -> *mut c_void {
        self.sp as *mut c_void
    }

    // No table of function starts is kept: the address of the frame stands
    // for those of its symbol, as libunwind.rs does where _Unwind_FindEnclosingFunction
    // is missing.
    pub fn symbol_address(&self) -> *mut c_void {
        self.ip()
    }

    // One image, mapped at the base the linker names; nothing else is loaded.
    pub fn module_base_address(&self) -> Option<*mut c_void> {
        None
    }
}

/// Walk the stack of the caller, handing each frame to `cb` until it answers
/// false or the walk reaches the end of the stack.
pub unsafe fn trace(mut cb: &mut dyn FnMut(&super::Frame) -> bool) {
    unsafe {
        _Unwind_Backtrace(step, (&raw mut cb).cast());
    }

    extern "C" fn step(ctx: *mut Context, arg: *mut c_void) -> c_int {
        // SAFETY: `arg` is the callback `trace` passed, alive for the walk.
        let cb = unsafe { &mut *arg.cast::<&mut dyn FnMut(&super::Frame) -> bool>() };
        // SAFETY: the unwinder hands a live context for this one step.
        let (ip, sp) = unsafe { (_Unwind_GetIP(ctx), _Unwind_GetCFA(ctx)) };
        // A return address of 0 is the bottom of the stack, not a frame.
        if ip == 0 {
            return END_OF_STACK;
        }
        let frame = super::Frame { inner: Frame { ip, sp } };
        if cb(&frame) { NO_REASON } else { END_OF_STACK }
    }
}
