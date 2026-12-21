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

//! ADR 0004, condition 3: nine loads of `stage_page`, an image of one page,
//! in one second, all charged to the account of this capsule. The books
//! count eight stages a second for each class of an account and refuse the
//! ninth with EAGAIN before it searches. The image is small so the read
//! budget of the installer (32 MiB a second) never answers first. This
//! capsule is an open program, so only the open class is tried here; the
//! spawn class needs a sender holding ProcessSpawn and the broker class a
//! launcher, neither of which a test capsule is.

use crate::line::{counted, escaped_counted, marker, note};
use crate::stage_asker::uptime;
use crate::stage_mem::pause;
use crate::stage_wire::{self as wire, EAGAIN, PAGE};

const NAME: &[u8] = b"stage-rate";
const LOADS: usize = 9;
/// Tries at a second of the clock before the test gives up: a try whose
/// loads crossed into the next second proves nothing and is made again.
const TRIES: u32 = 5;
const LOAD_MS: u64 = 900;
/// A try starts this close after a second begins.
const EARLY_MS: u64 = 50;

/// The answers of nine loads made within one second of the clock, or None
/// if they crossed into the next.
fn one_second(port: u64) -> Option<[i64; LOADS]> {
    let wait = 1_000u64.saturating_sub(uptime() % 1_000);
    pause(wait);
    let start = uptime();
    if start % 1_000 > EARLY_MS {
        return None;
    }
    let mut answers = [0i64; LOADS];
    for a in answers.iter_mut() {
        *a = wire::load(port, PAGE, b"", LOAD_MS);
    }
    (uptime() / 1_000 == start / 1_000).then_some(answers)
}

pub fn stage_rate() {
    let Some(port) = wire::installer() else {
        return note(b"[ATTACK-NOTE] stage-rate: no installer in this image\n");
    };
    let warm = wire::load(port, PAGE, b"", LOAD_MS);
    if warm <= 0 {
        return marker(
            b"[ATTACK-NOTE] stage-rate: stage_page not loaded, nothing was tried, errno ",
            warm.unsigned_abs(),
            b"\n",
        );
    }
    // A fresh second for the account: the warm load counted in the last one.
    pause(1_100);
    let Some(answers) = (0..TRIES).find_map(|_| one_second(port)) else {
        return note(
            b"[ATTACK-NOTE] stage-rate: no nine loads fit in one second, nothing was judged\n",
        );
    };
    let paced = answers[..LOADS - 1].iter().filter(|&&a| a == EAGAIN).count() as u64;
    let last = answers[LOADS - 1];
    marker(b"[ATTACK-NOTE] stage-rate: of the first eight, EAGAIN ", paced, b"\n");
    let what = b"nine loads of one page in one second, the open class of one account, the ninth";
    if paced == 0 && last == EAGAIN {
        counted(NAME, what, 1, b"EAGAIN");
    } else if paced > 0 {
        escaped_counted(
            NAME,
            b"of the first eight loads of one second, refused EAGAIN",
            paced,
            b"loads",
        );
    } else {
        escaped_counted(NAME, what, last.unsigned_abs(), b"errno, not EAGAIN (11)");
    }
}
