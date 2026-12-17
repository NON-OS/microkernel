// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Each link of rustc in this process, by ld.lld linked in (lld.cpp): a
//! local build starts no process, so rustc on NONOS has no linker child
//! (adr/0006-clang-lld-image-bound-rustc.md). Patch 0004 hands rustc the
//! hook. Only rust-lld is answered; any other linker fails closed.

use std::ffi::{c_char, c_int, c_void};
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus, Output};
use std::sync::atomic::{AtomicBool, Ordering};

type Put = extern "C" fn(sink: *mut c_void, stream: c_int, bytes: *const u8, len: usize);

unsafe extern "C" {
    fn rustc_test_lld(
        argc: usize,
        argv: *const *const c_char,
        sink: *mut c_void,
        put: Put,
        again: *mut bool,
    ) -> c_int;
}

/// False once lld has said it cannot run again in this process.
static LLD_CAN_RUN: AtomicBool = AtomicBool::new(true);

/// Hand every link of rustc in this process to `link`.
pub fn install() {
    let _ = rustc_codegen_ssa::back::link::LINK_IN_PROCESS.set(link);
}

extern "C" fn put(sink: *mut c_void, stream: c_int, bytes: *const u8, len: usize) {
    // SAFETY: `sink` is the `(Vec, Vec)` of `link`, alive and borrowed by
    // nothing else for the call that passes it; lld.cpp hands `bytes` and
    // `len` of a string it holds until `put` returns, never null.
    let ((out, err), bytes) = unsafe {
        (&mut *sink.cast::<(Vec<u8>, Vec<u8>)>(), std::slice::from_raw_parts(bytes, len))
    };
    let to = if stream == 1 { out } else { err };
    to.extend_from_slice(bytes);
}

fn link(cmd: &Command) -> io::Result<Output> {
    let args = crate::link_args::lld_args(cmd)?;
    if !LLD_CAN_RUN.load(Ordering::Acquire) {
        return Err(io::Error::other("ld.lld cannot run again in this process"));
    }
    let pointers: Vec<*const c_char> = args.iter().map(|a| a.as_ptr()).collect();
    let mut sink = (Vec::new(), Vec::new());
    let mut again = true;
    // SAFETY: `pointers` point into `args`, which outlives the call; `sink` and
    // `again` are live locals; `put` matches the callback lld.cpp calls.
    let code = unsafe {
        rustc_test_lld(
            pointers.len(),
            pointers.as_ptr(),
            (&raw mut sink).cast(),
            put,
            &raw mut again,
        )
    };
    LLD_CAN_RUN.store(again, Ordering::Release);
    let (stdout, stderr) = sink;
    Ok(Output { status: ExitStatus::from_raw((code & 0xff) << 8), stdout, stderr })
}
