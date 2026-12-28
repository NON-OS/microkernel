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

//! Proving a program, laying it out, and making it runnable.

use nonos_libc::mk_foreign_start;

use super::guest::{Guest, STACK_SIZE, STACK_TOP};
use super::image;
use super::launch::Launch;
use super::say::say;

mod prove;
pub(super) use prove::prove;

/*
 * The launch is taken, not borrowed: once the program is mapped its bytes are
 * never read again, and kept they would hold up to 16 MiB of the heap that
 * every later execve reads its own program into. They go when this returns.
 */
pub(super) fn start(guest: &mut Guest, launch: Launch) -> Result<(), &'static [u8]> {
    let (path, bytes) = (&launch.path[..], &launch.bytes[..]);
    /* Run inside an image: its own program, proved first, is what the
     * program starts as an exec of (terminal_launch/within.rs). */
    let under = match &launch.under {
        Some((own, image)) => match prove(own, image, &launch.origin) {
            Ok(app) => Some(app),
            Err(why) => {
                let line = alloc::format!(
                    "linux: {} does not run: the proof of its image's program was refused ({why})\n",
                    alloc::string::String::from_utf8_lossy(path)
                );
                say(line.as_bytes());
                return Err(&b"[LINUX] unproven program\n"[..]);
            }
        },
        None => None,
    };
    guest.app = match prove(path, bytes, &launch.origin) {
        Ok(app) => app,
        Err(why) => {
            /* Named, and why, where the person who typed it reads it. */
            let line = alloc::format!(
                "linux: {} does not run: its proof was refused ({why})\n",
                alloc::string::String::from_utf8_lossy(path)
            );
            say(line.as_bytes());
            return Err(&b"[LINUX] unproven program\n"[..]);
        }
    };
    let run = !super::gtk_prep::helping();
    if run {
        // The run's own policy, for its family's network grant (net/grant).
        super::net::grant::keep(guest.app.policy.encode());
        super::start_time::reached(super::start_time::PROVED);
    }
    // Its home is the listing's, and its box no more than the listing's.
    let home = under.as_ref().map(|u| (u.policy.listing_id, u.policy.program_blake3));
    if let Some(under) = under {
        guest.app = under.exec(&super::boxed::exec_program(guest.app));
    }
    guest.app = super::boxed::narrow(guest.app);
    super::terminal_hand::to_terminal(guest)?;
    super::seal_note::seal_app(&guest.app.app_id);
    super::app::grant(&guest.app);
    let (listing, program) =
        home.unwrap_or((guest.app.policy.listing_id, guest.app.policy.program_blake3));
    let key = super::app::home_key(&listing, &program);
    super::start_home::open(guest, key)?;
    let (image, entry, interp_base) = image::program(guest, bytes).map_err(|e| e.why())?;
    if run {
        super::start_time::reached(super::start_time::LOADED);
    }
    guest.map(STACK_TOP - STACK_SIZE, STACK_SIZE, true, false);
    let mut argv = alloc::vec![launch.argv0.clone().unwrap_or_else(|| path.to_vec())];
    argv.extend(super::app::start_args(&launch, &guest.app.policy)?);
    let env = super::env::with_pwd(&guest.cwd, super::gtk_prep::mesa());
    let rsp = image::build(guest, STACK_TOP, &image, interp_base, &argv, &env)
        .ok_or(&b"[LINUX] stack refused\n"[..])?;
    match mk_foreign_start(guest.pid, entry, rsp) {
        n if n < 0 => Err(&b"[LINUX] start refused\n"[..]),
        _ => Ok(()),
    }
}
