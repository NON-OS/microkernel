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

/// How long to sleep between two tries. Sixty-four yields stood here: a
/// yield hands the processor only to a process of higher rank, so on one
/// CPU with no display, where the setup never holds, the wait held the
/// processor from every process of lower rank. The shell and the login
/// screen sleep the same way.
const RETRY_MS: u64 = 20;

/// Run the setup until it holds. Each reason it waits for is said once, when
/// it first comes: a step that never holds (a service missing, a map the
/// kernel refuses on a short machine) is named, not waited on in silence.
pub fn wait_for_setup() -> crate::state::Context {
    let mut said = None;
    loop {
        match crate::setup::run() {
            Ok(ctx) => return ctx,
            Err(why) => {
                if said != Some(why) {
                    said = Some(why);
                    let line = alloc::format!("[WM] setup waits: {why}; trying again\n");
                    let _ = nonos_libc::slice::debug_held::debug_line_if_held(line.as_ref());
                }
                let _ = mk_idle_ms(RETRY_MS);
            }
        }
    }
}
