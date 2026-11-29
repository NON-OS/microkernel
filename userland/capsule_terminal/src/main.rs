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

#![no_std]
#![no_main]

extern crate alloc;

mod command;
mod event;
mod git;
mod jobs;
mod layout;
mod mixnet;
mod paint;
mod palette;
mod rail;
mod term;
mod world;

#[cfg(all(feature = "nonos-autorun-selftest", feature = "agentproof-headless"))]
compile_error!("the selftest and the headless AgentProof run are two different terminals");

#[cfg(not(any(feature = "nonos-autorun-selftest", feature = "agentproof-headless")))]
use nonos_app_skeleton::run;

/// # Safety
///
/// This is the capsule entry point. The loader calls it exactly once on a
/// freshly initialized stack with no live Rust state, and it never returns.
/// It must not be called from Rust code.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    /*
     * Each tab keeps a screen and its history. The default 16 MiB heap left
     * room for a few hundred lines; this holds thousands in every tab.
     */
    const TERMINAL_HEAP: usize = 64 * 1024 * 1024;
    let _ = nonos_libc::heap_init_sized(TERMINAL_HEAP);
    #[cfg(feature = "nonos-autorun-selftest")]
    {
        term::terminal::selftest::main()
    }
    #[cfg(feature = "agentproof-headless")]
    {
        term::terminal::agentproof::boot::main()
    }
    #[cfg(not(any(feature = "nonos-autorun-selftest", feature = "agentproof-headless")))]
    {
        run(term::Terminal::new)
    }
}
