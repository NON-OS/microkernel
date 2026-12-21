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

//! The child halves of the stage checks, each a copy of this capsule the
//! parent starts with a mode in argv: its own thread group, with its own
//! stage account, whose end the parent watches.

use std::io::BufRead;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use crate::stage_wire::{alive, end_group, installer, kill, load, my_tid, Answer, PAD};

const LOAD_MS: u64 = 30_000;
const WAIT: Duration = Duration::from_secs(10);

static SENDER: AtomicU32 = AtomicU32::new(0);

fn delay_ms() -> u64 {
    std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(0)
}

fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// "stage-kill <ms>": a thread asks the installer to load `stage_pad` and
/// the group ends `ms` later, the installer still at it.
pub fn group_end() -> i32 {
    let Some(port) = installer() else { return 2 };
    std::thread::spawn(move || load(port, PAD, LOAD_MS));
    sleep_ms(delay_ms());
    end_group()
}

/// "stage-sender <ms>": a thread asks for the load and its sibling kills
/// it `ms` later; the group then ends once the thread is gone.
pub fn sender_killed() -> i32 {
    let Some(port) = installer() else { return 2 };
    std::thread::spawn(move || {
        SENDER.store(my_tid(), Ordering::Release);
        load(port, PAD, LOAD_MS)
    });
    let until = Instant::now() + WAIT;
    while SENDER.load(Ordering::Acquire) == 0 && Instant::now() < until {
        sleep_ms(1);
    }
    let tid = SENDER.load(Ordering::Acquire);
    if tid == 0 {
        return 3;
    }
    sleep_ms(delay_ms());
    if kill(tid) < 0 {
        return 4;
    }
    while alive(tid) && Instant::now() < until + WAIT {
        sleep_ms(1);
    }
    if alive(tid) {
        5
    } else {
        end_group()
    }
}

/// "stage-go": wait for a line on stdin, load `stage_pad` once and print
/// how it ended, so the parent sets the moment and reads the answer.
pub fn go() -> i32 {
    let Some(port) = installer() else { return 2 };
    let mut line = String::new();
    if std::io::stdin().lock().read_line(&mut line).is_err() {
        return 3;
    }
    match load(port, PAD, LOAD_MS) {
        Answer::Child(pid) => println!("STAGE child {pid}"),
        Answer::Refused(e) => println!("STAGE refused {e}"),
        Answer::Call(e) => println!("STAGE call {e}"),
    }
    0
}
