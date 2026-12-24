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

//! A `[CAP-DENY]` line on the console. Every refusal site of the kernel
//! writes through here, and so into the tail the Terminal's `log` reads:
//! cleaned of control bytes (cap_deny_line.rs), and under the per-tag
//! budget of the log echo (src/log/backend/serial_budget.rs), so a refusal
//! provoked in a loop can neither hold a CPU at 115200 baud nor flush the
//! tail. Lines over the budget are counted and said before the next one.
//! A line already said this boot is counted, not said again, but at each
//! power of ten of its count (cap_deny_repeat.rs).

#[path = "../../log/backend/serial_budget.rs"]
mod serial_budget;

use super::cap_deny_line::{clean, MAX};
use super::cap_deny_repeat::{Repeats, Said};
use serial_budget::{tag, Budget, Echo};
use spin::Mutex;

static BUDGET: Mutex<Budget> = Mutex::new(Budget::new());
static REPEATS: Mutex<Repeats> = Mutex::new(Repeats::new());

pub fn cap_deny(line: &str) {
    let mut buf = [0u8; MAX];
    let n = clean(line.as_bytes(), &mut buf);
    let said = REPEATS.lock().note(&buf[..n]);
    if said == Said::Quiet {
        return;
    }
    let echo = BUDGET.lock().admit(&buf[..n], crate::time::timestamp_millis());
    match echo {
        Echo::Not => return,
        Echo::After(held) => {
            let named = core::str::from_utf8(tag(&buf[..n])).unwrap_or("[CAP-DENY]");
            super::println(alloc::format!("[LOG] {held} lines of {named} not echoed").as_bytes())
        }
        Echo::Line => {}
    }
    match said {
        Said::Again(count) => {
            let first = core::str::from_utf8(&buf[..n]).unwrap_or("[CAP-DENY]");
            super::println(alloc::format!("{first} ({count} times this boot)").as_bytes())
        }
        _ => super::println(&buf[..n]),
    }
}
