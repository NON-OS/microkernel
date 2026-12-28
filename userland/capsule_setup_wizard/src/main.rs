#![no_std]
#![no_main]

extern crate alloc;

mod apps;
mod clients;
mod consent;
mod host;
mod keep;
mod keyless;
mod lock;
mod name;
mod network;
mod protocol;
mod qwen;
mod render;
mod server;
mod setup;
mod state;
mod text;

use nonos_libc::{heap_init, mk_exit, slice::bytes::debug_line};

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }
    let late = match keep::already_done() {
        keep::Kept::Done(apps_off) => keep::start_kept(apps_off, None),
        keep::Kept::Ask => false,
        keep::Kept::Late => true,
    };
    let ctx = match setup::run() {
        Ok(ctx) => ctx,
        Err(why) => {
            /*
             * Setup ending is what starts the rest of the desktop, so a setup
             * that cannot run says why before the desktop comes up without it.
             */
            say(b"[SETUP] not started: ");
            say(why.as_bytes());
            say(b"; the desktop starts without first-boot setup\n");
            mk_exit(2)
        }
    };
    let mut ctx = ctx;
    ctx.store_late = late;
    server::restore_poll::poll(&mut ctx);
    server::runner::run(ctx)
}

fn say(line: &[u8]) {
    let _ = debug_line(line.as_ref());
}
