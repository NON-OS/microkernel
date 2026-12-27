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

//! One bring-up attempt over the controllers discovery found, in the order it
//! ranked them, and the one chosen served.

use alloc::vec::Vec;

use super::bring_up::stopped;
use super::start::start;
use core::sync::atomic::{AtomicU64, Ordering};

use super::carries::carries_nonos;
use crate::discover::choice::{choose, settled, Choice, Outcome, Try};
use crate::discover::Candidates;
use crate::error::{NvmeError, NvmeResult};
use crate::setup::{hmb, say, Driver};

/// How long after the first attempt began a disk that failed may still hold
/// back a blank one (`choice::choose`): inside the shared bring-up budget,
/// with room for the attempt after.
const NONOS_WAIT_MS: u64 = 6_000;
const _: () = assert!(NONOS_WAIT_MS < nonos_libc::bringup::BRINGUP_BUDGET_MS);

/// When the first attempt began; 0 before it.
static FIRST_MS: AtomicU64 = AtomicU64::new(0);

/// One bring-up attempt over the controllers discovery found, in the order
/// it ranked them. Each is brought up in turn until a disk that carries NONOS
/// is up; the one `choice::choose` picks is served and every other is
/// dropped, which disables it and releases what it held. An attempt that
/// serves nothing fails, and the shared schedule tries again.
pub fn run(found: &Candidates) -> NvmeResult<Driver> {
    let mut up: Vec<Option<Driver>> = Vec::new();
    let mut tries: Vec<Try> = Vec::new();
    let now = crate::clock::uptime_ms().unwrap_or(0).max(1);
    let first = match FIRST_MS.compare_exchange(0, now, Ordering::Relaxed, Ordering::Relaxed) {
        Ok(_) => now,
        Err(first) => first,
    };
    let mut last_err = NvmeError::UnsupportedController;
    for dev in found.iter() {
        let asked = hmb::extras();
        let mut nonos = false;
        let outcome = match stopped(*dev).and_then(|(device, epoch)| start(*dev, device, epoch)) {
            Ok(mut driver) => {
                let outcome = if driver.io.is_some() { Outcome::Io } else { Outcome::NoIo };
                nonos = carries_nonos(&mut driver);
                up.push(Some(driver));
                outcome
            }
            Err(e) => {
                say::attempt_failed(dev, e);
                if asked {
                    hmb::extras_failed();
                }
                last_err = e;
                up.push(None);
                Outcome::Failed
            }
        };
        let t = Try { cache: dev.cache, outcome, nonos };
        tries.push(t);
        if settled(t) {
            break;
        }
    }
    let spent = crate::clock::uptime_ms().unwrap_or(u64::MAX).saturating_sub(first);
    match choose(&tries, spent < NONOS_WAIT_MS) {
        Choice::Serve(i) => match up.get_mut(i).and_then(Option::take) {
            Some(driver) => {
                say::serving(&driver);
                Ok(driver)
            }
            None => Err(last_err),
        },
        Choice::Retry => Err(last_err),
    }
}
