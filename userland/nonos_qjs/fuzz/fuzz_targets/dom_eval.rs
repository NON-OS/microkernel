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

//! Any script a page could carry, run with the browser C DOM bindings
//! (vendor/dom_*.inc, 2,426 lines) installed over a real tree: elements,
//! text, attributes and styles a script can create, move, clone, query and
//! remove. The bindings trust nothing the host or the script hands them;
//! the host here answers as the browser does, with -1 for no node and
//! node ids that may be stale. Same heap, stack and budget as js_eval.

#![no_main]

use core::ffi::{c_char, c_void, CStr};
use std::sync::OnceLock;
use std::time::Instant;

use libfuzzer_sys::fuzz_target;
use nonos_qjs::{Engine, Limits};

static START: OnceLock<Instant> = OnceLock::new();
extern "C" fn clock() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}
extern "C" fn wall() -> i64 {
    1_767_225_600_000 + clock() as i64
}

mod dom_tree;

/// The host pointer the callbacks ignore, for one callback calling another.
const H: *mut c_void = core::ptr::null_mut();

pub(crate) unsafe fn s(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    CStr::from_ptr(p).to_string_lossy().into_owned()
}
extern "C" {
    fn malloc(n: usize) -> *mut u8;
}
pub(crate) fn owned(v: &str) -> *mut c_char {
    // SAFETY: `p` is checked non-null, and malloc gave it v.len() + 1
    // bytes: the copy and the NUL fill exactly that.
    unsafe {
        let p = malloc(v.len() + 1);
        assert!(!p.is_null(), "malloc");
        core::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len());
        *p.add(v.len()) = 0;
        p as *mut c_char
    }
}

macro_rules! host {
    ($(fn $name:ident($($a:ident: $ty:ty),*) -> $r:ty $body:block)*) => {$(
        #[no_mangle]
        pub unsafe extern "C" fn $name(_h: *mut c_void $(, $a: $ty)*) -> $r $body
    )*};
}

mod dom_host_edit;
mod dom_host_read;

use dom_tree::reset;

const HEAP: usize = 32 * 1024 * 1024;
const STACK: usize = 1024 * 1024;
const BUDGET_MS: u64 = 200;

fuzz_target!(|data: &[u8]| {
    let Ok(code) = core::str::from_utf8(data) else { return };
    reset();
    let limits = Limits { memory: HEAP, stack: STACK, budget_ms: BUDGET_MS, clock, wall };
    let Some(e) = Engine::with_limits(limits) else { return };
    // SAFETY: no callback reads the host pointer, since the tree is the
    // static above, so a dangling non-null address is never followed.
    unsafe { e.install_dom(1 as *mut c_void) };
    let _ = e.eval(code);
    let _ = e.dispatch_event(1, "click");
    let _ = e.flush_timers(clock() + 60_000);
    let _ = e.take_stop();
});
