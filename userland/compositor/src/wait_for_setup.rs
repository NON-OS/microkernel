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

use nonos_libc::{mk_idle_ms, mk_uptime_ms};

use crate::refusal_note::{note, Note, NO_DISPLAY};
use crate::say::{say, say_display};
use crate::state::Context;
use crate::waiting_line::waiting_line;

// How long the display drivers get to announce themselves before the GOP
// framebuffer is taken, so a machine with a display driver uses it and
// real hardware takes the GOP route. On the uptime clock: six rounds of 64
// yields lasted however long the yields took, and that changes with the
// number of cores. A driver that announces later still gets the display
// through upgrade_from_gop.
const VIRTIO_WAIT_MS: i64 = 500;
// Between two asks, so a machine with neither display does not spin. The
// wait between asks is a sleep: it was a run of yields, which hand the
// processor only to a process of higher rank, so on one CPU with no
// display the wait held it from every process of lower rank.
const RETRY_MS: u64 = 20;

pub fn wait_for_setup() -> Context {
    let start = mk_uptime_ms();
    let (mut first_fail, mut said, mut logged) = (None, false, false);
    loop {
        if let Ok(ctx) = crate::setup::run_display() {
            return fitted(ctx, "on");
        }
        if mk_uptime_ms().saturating_sub(start) >= VIRTIO_WAIT_MS {
            match crate::setup::run_gop() {
                Ok(ctx) => return fitted(ctx, "on"),
                Err(why) => {
                    let now = mk_uptime_ms();
                    let since = now.saturating_sub(*first_fail.get_or_insert(now));
                    match note(since, said, logged) {
                        Note::Say => {
                            say(&waiting_line(why, false));
                            said = true;
                        }
                        Note::Log => {
                            say(&waiting_line(why, true));
                            say(NO_DISPLAY);
                            logged = true;
                        }
                        Note::Quiet => {}
                    }
                }
            }
        }
        let _ = mk_idle_ms(RETRY_MS);
    }
}

fn fitted(mut ctx: Context, path: &str) -> Context {
    crate::setup::fit_canvas(&mut ctx);
    say_display(&ctx, path);
    ctx
}
