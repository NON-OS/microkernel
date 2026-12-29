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

//! Bring one Linux program up and stay with it until it ends.

use nonos_libc::{mk_exit, mk_foreign_spawn};

use super::guest::Guest;
pub(super) use super::say::say;
use super::serve::serve;
use super::source::source;
use super::start_guest::start;
pub(super) use super::start_say::routine;

pub fn run() -> ! {
    super::start_say::clock::begin();
    super::start_time::begin();
    super::heap::init();
    routine(b"[LINUX] personality up\n");
    // The keep role writes a kept home's files and runs nothing (keep/);
    // the box capsule is never that role and has no such loop.
    #[cfg(not(feature = "box-only"))]
    if let Some(home) = super::request::keep_request() {
        mk_exit(super::keep::serve(home))
    }
    // The box capsule installs and removes nothing (box_only.rs).
    if let Some(asked) = super::request_install::install_request().filter(|_| !super::box_only::ON)
    {
        super::start_install::install(asked)
    }
    if let Some(name) = super::request::uninstall_request().filter(|_| !super::box_only::ON) {
        super::start_install::uninstall(&name)
    }
    /* source() has said why when it starts nothing. */
    let Some(launch) = source() else { super::start_stop::stop("no program to run", 1) };
    super::start_time::reached(super::start_time::READ);
    if !super::file::prepare_private() {
        say(b"[LINUX] no private directories, not starting\n");
        super::start_stop::stop("no private folders", 1)
    }
    // GTK's tools run before the program's guest exists: one made beside it
    // joins its seal family and starts it, and the seal then refuses the
    // program's note (seal_note.rs), so the run would not be kept.
    super::start_say::clock::prep(|| super::gtk_prep::prepare(&launch.bytes));
    super::start_time::reached(super::start_time::PREP);
    // Before the guest exists, so the shell has the run's tile by the time
    // the guest's first window opens (window_tile.rs).
    super::window_tile::name_to_shell();
    // The guest begins a family whose seal records its own proofs.
    super::attest_seen::forget();
    let pid = mk_foreign_spawn(b"linux");
    if pid < 0 {
        super::start_stop::no_guest(pid)
    }
    super::start_time::reached(super::start_time::FAMILY);
    super::call::mark_start();
    let mut guest = Guest::new(pid as u32);
    guest.links = alloc::rc::Rc::new(super::guest::Links::load());
    let path = launch.path.clone();
    let code = match start(&mut guest, launch) {
        Ok(()) => {
            routine(b"[LINUX] guest running\n");
            super::start_time::reached(super::start_time::RUNNING);
            serve(guest)
        }
        Err(step) => {
            super::file::clear_private();
            // The person who typed it reads why, not only the log's marker.
            if let Some(line) = super::start_words::refused(&path, step) {
                say(line.as_bytes());
            }
            say(step);
            super::start_stop::stop(super::start_stop::why(step), 2)
        }
    };
    // Its program stopped on its own: the kept home's whole goes to the
    // disk before its folders go (keep/run.rs).
    let _ = super::keep::save_now();
    super::keep::end();
    super::file::clear_private();
    routine(b"[LINUX] guest exited\n");
    super::start_time::say("done");
    mk_exit(code)
}
