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

//! The SMC of an Apple machine, held by the kernel and by nothing else:
//! capsules get readings through the calls every machine has, never a key.
//! Stepped from the loop of init (userspace/init/supervisor/loop_impl.rs),
//! about every 20 ms, in a process and never in an interrupt; no step waits,
//! so an SMC that is dead or absent costs the boot nothing. It starts only
//! when the device tree names an SMC. Once it fails it stays down until the
//! next boot, said once.

use spin::Mutex;

use super::asc_window::AscWindow;
use super::rtkit_session::SessionError;
use super::smc_link::{Link, LinkError, Told};
use super::smc_report::{self as report, Button};
use super::smc_window;
use crate::hardware::broker::acpi::power_key;
use crate::sys::boot_log;

/// Turns one step takes: the two parts of smc_rounds.rs ending at once,
/// the next command, and one over.
const TURNS_MAX: usize = 4;

enum Service {
    New,
    Held(Link<AscWindow>, Button),
    Off,
}

static SERVICE: Mutex<Service> = Mutex::new(Service::New);

pub fn step() {
    // That build wakes the SMC itself, to print what it says (smc_window.rs).
    if cfg!(feature = "nonos-apple-smc-probe") {
        return;
    }
    let now = crate::time::monotonic_ns();
    let mut service = SERVICE.lock();
    if matches!(*service, Service::New) {
        *service = match smc_window::mailbox() {
            Some((regs, memory)) => Service::Held(Link::wake(regs, memory, now), Button::default()),
            None => Service::Off,
        };
    }
    let Service::Held(link, button) = &mut *service else { return };
    if let Err(e) = turns(link, button, now) {
        *service = Service::Off;
        boot_log::ok("SMC", why(e));
    }
}

fn turns(link: &mut Link<AscWindow>, button: &mut Button, now: u64) -> Result<(), LinkError> {
    for _ in 0..TURNS_MAX {
        match link.step(now)? {
            Told::Nothing => break,
            Told::Up => boot_log::ok("SMC", "up; its keys are read, none is written"),
            Told::Battery => {
                let now_ms = crate::sys::clock::since_boot_ms();
                report::battery(|k| link.got(k), now_ms);
                report::heat(|k| link.got(k), now_ms);
            }
            Told::LidButton => {
                report::lid_button(button, |k| link.got(k), power_key::lid, power_key::press)
            }
        }
    }
    Ok(())
}

fn why(e: LinkError) -> &'static str {
    match e {
        LinkError::Timeout => "no answer; battery, lid and power button are not known",
        LinkError::Session(SessionError::NoBuffer(_)) => {
            "refused: it asked for RAM, and no IOMMU confines it"
        }
        LinkError::Session(SessionError::Crashed) => "crashed; not used again until a restart",
        LinkError::Session(_) | LinkError::Smc(_) => "failed; not used again until a restart",
    }
}
