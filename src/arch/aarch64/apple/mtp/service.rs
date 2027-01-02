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

//! MTP held by the kernel (docs/apple/input-mtp.md): started once init runs,
//! stepped from its loop (userspace/init/supervisor/loop_impl.rs), about every
//! 20 ms, and from each read of the driver of the keyboard, so a key does not
//! wait for init. Always in a process, never in an interrupt; no step waits,
//! so an MTP that is dead or absent costs the boot nothing. Once it fails it
//! stays down until the next boot, said once.

use spin::Mutex;

use super::super::mtp_state::Off;
use super::driver::{start, Starting, Stepped};
use super::run::Running;
use super::state;
use crate::sys::boot_log;

/// Packets one step takes, so an MTP that never stops talking holds nobody.
const ROUNDS: usize = 16;

enum Service {
    New,
    Waking(Starting),
    Up(Running),
    Off,
}

static SERVICE: Mutex<Service> = Mutex::new(Service::New);

pub fn step() {
    // Held, another CPU is at this step already: nothing to wait for.
    let Some(mut service) = SERVICE.try_lock() else { return };
    if matches!(&*service, Service::Off) {
        return;
    }
    let was = core::mem::replace(&mut *service, Service::Off);
    *service = next(was, crate::time::monotonic_ns()).unwrap_or_else(|why| {
        state::off(why);
        boot_log::ok("MTP", state::keyboard_waits_for().unwrap_or_default());
        Service::Off
    });
    match &*service {
        Service::Waking(starting) => state::reached(starting.reached()),
        Service::Up(running) => state::reached(running.reached()),
        Service::New | Service::Off => return,
    }
    state::look_at_dart();
}

fn next(was: Service, now: u64) -> Result<Service, Off> {
    Ok(match was {
        Service::New => start(now)?.map_or(Service::Off, Service::Waking),
        Service::Waking(starting) => match starting.step(now)? {
            Stepped::Waking(starting) => Service::Waking(starting),
            Stepped::Up(mtp) => {
                boot_log::ok("MTP", "up; the built-in keyboard is read through its DART");
                Service::Up(Running::new(mtp))
            }
        },
        Service::Up(mut running) => match running.poll(now, ROUNDS) {
            Ok(()) => Service::Up(running),
            Err(e) => {
                running.stop();
                return Err(e);
            }
        },
        Service::Off => Service::Off,
    })
}
