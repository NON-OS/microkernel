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

//! MkJob, at run time: a stop stops the child and a continue lets it go on.
//! The child counts as fast as it can on its stdout; a thread here counts
//! the lines that arrive. After the stop, and once what was already on its
//! way has arrived, no line may come for STILL; after the continue, lines
//! must come again. Run on more than one CPU, the child is on another CPU
//! when it is stopped, which is the case the kernel's stop has to reach
//! across CPUs for (process/job, 2f6b40b77e).

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const MJOB: u64 = super::raw::tag4(b"MJOB");
const STOP: u64 = 1;
const CONTINUE: u64 = 2;
/// How long a stopped child must stay silent.
const STILL: Duration = Duration::from_millis(300);
/// How long what the child wrote before the stop may keep arriving.
const SETTLE: Duration = Duration::from_millis(500);

/// The child: count, one line each, until killed.
pub fn count() -> i32 {
    let mut n: u64 = 0;
    loop {
        println!("tick {n}");
        n += 1;
    }
}

fn job(pid: u32, op: u64) -> i64 {
    super::raw::call4(MJOB, u64::from(pid), op, 0, 0)
}

/// Lines seen, waiting until they stop changing for `quiet` or `limit` ends.
fn settled(seen: &AtomicU64, quiet: Duration, limit: Duration) -> Option<u64> {
    let end = Instant::now() + limit;
    let mut last = seen.load(Ordering::Acquire);
    let mut since = Instant::now();
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
        let now = seen.load(Ordering::Acquire);
        if now != last {
            last = now;
            since = Instant::now();
        } else if since.elapsed() >= quiet {
            return Some(now);
        }
    }
    None
}

pub fn check() -> Result<String, String> {
    let mut child = Command::new(super::parent::SELF)
        .arg("count")
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    let pid = child.id();
    let out = child.stdout.take().ok_or("no stdout")?;
    let seen = Arc::new(AtomicU64::new(0));
    let reader = {
        let seen = Arc::clone(&seen);
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines() {
                if line.is_err() {
                    break;
                }
                seen.fetch_add(1, Ordering::AcqRel);
            }
        })
    };
    let verdict = (|| {
        std::thread::sleep(Duration::from_millis(300));
        let before = seen.load(Ordering::Acquire);
        if before == 0 {
            return Err("the child printed nothing".to_string());
        }
        let rc = job(pid, STOP);
        if rc != 0 {
            return Err(format!("MkJob stop answered {rc}"));
        }
        let stopped = settled(&seen, STILL, SETTLE + STILL)
            .ok_or_else(|| format!("lines kept coming {} ms after the stop", (SETTLE + STILL).as_millis()))?;
        std::thread::sleep(STILL);
        let later = seen.load(Ordering::Acquire);
        if later != stopped {
            return Err(format!("{} lines while stopped", later - stopped));
        }
        let rc = job(pid, CONTINUE);
        if rc != 0 {
            return Err(format!("MkJob continue answered {rc}"));
        }
        std::thread::sleep(Duration::from_millis(300));
        let resumed = seen.load(Ordering::Acquire);
        if resumed <= later {
            return Err("no line after the continue".to_string());
        }
        Ok(format!(
            "{before} lines before, none in {} ms stopped, {} after the continue",
            STILL.as_millis(),
            resumed - later
        ))
    })();
    let _ = child.kill();
    let _ = child.wait();
    let _ = reader.join();
    verdict
}
