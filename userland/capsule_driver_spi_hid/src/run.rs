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

//! The driver's loop. A device not yet ready is brought up again every half
//! second, BRING_UP_TRIES times in a row at most, then given up on
//! (EXIT_GAVE_UP); one that is, is read when its interrupt line rang. Until the
//! line has rung once, and after it has been quiet a while (trust.rs), it is
//! not trusted, and reads go by timer as they do where the firmware named no
//! line or gpio0 cannot say.

use nonos_libc::{mk_exit, mk_idle_ms, EXIT_GAVE_UP};

use crate::bring_up::bring_up;
use crate::input::poll;
use crate::link::Link;
use crate::retry::Tries;
use crate::spi::doorbell;
use crate::state::State;
use crate::trust::Pace;

const RETRY_MS: u64 = 500;
/// A quiet, trusted line is looked at again this soon.
const LINE_MS: u64 = 2;
/// Reads by timer: a pad reports about every 8 ms.
const TIMER_MS: u64 = 4;
const GAVE_UP: &str = "driver.spi_hid: device never ready, given up\n";

pub fn run(l: Link, mut state: State) -> ! {
    let mut tries = Tries::default();
    loop {
        if !state.found() {
            if let Err(why) = bring_up(&l, &mut state) {
                say_once(&mut state, why);
                if tries.failed() {
                    crate::diag::line(alloc::string::String::from(GAVE_UP));
                    mk_exit(EXIT_GAVE_UP);
                }
                let _ = mk_idle_ms(RETRY_MS);
                continue;
            }
            tries = Tries::default();
            crate::diag::line(alloc::string::String::from("driver.spi_hid: device ready\n"));
        }
        let rang = l.choice.line.and_then(|(uid, pin)| doorbell(l.port, uid, pin));
        match state.line.pace(rang, uptime_ms()) {
            Pace::Read => poll(&mut state),
            Pace::Wait => {
                let _ = mk_idle_ms(LINE_MS);
            }
            Pace::Timed => {
                poll(&mut state);
                let _ = mk_idle_ms(TIMER_MS);
            }
        }
    }
}

fn say_once(state: &mut State, why: &str) {
    if !state.said {
        state.said = true;
        crate::diag::line(alloc::format!("{why}\n"));
    }
}

/// Milliseconds since boot; a clock that will not say reads as 0.
fn uptime_ms() -> u64 {
    u64::try_from(nonos_libc::mk_uptime_ms()).unwrap_or(0)
}
