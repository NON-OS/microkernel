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
use nonos_libc::mk_idle_ms;

/// How long to sleep between attempts. Short enough that a setup which becomes
/// ready is picked up without a visible pause, long enough to cost nothing.
const RETRY_MS: u64 = 250;

/// Run the setup until it holds. Each reason it waits for is said once, when
/// it first comes: a step that never holds (a service missing, a map the
/// kernel refuses on a short machine) is named, not waited on in silence.
pub fn wait_for_setup() -> crate::state::Context {
    let mut said = None;
    loop {
        match crate::setup::run() {
            Ok(ctx) => return ctx,
            Err(why) if said != Some(why) => {
                said = Some(why);
                let line = alloc::format!("[LOGIN] setup waits: {why}; trying again\n");
                let _ = nonos_libc::slice::debug_held::debug_line_if_held(line.as_ref());
            }
            Err(_) => {}
        }
        // Sixty-four yields, not a wait. `mk_yield` returns immediately when
        // nothing else wants the processor, so on an idle machine this loop ran
        // flat out: login held eighty-eight percent of the core for as long as
        // the desktop was up, still spinning on a setup step that would not
        // arrive any sooner for it. A quarter second of real sleep costs four
        // wakeups a second and answers just as fast.
        mk_idle_ms(RETRY_MS);
    }
}
