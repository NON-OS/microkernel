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
use super::smc_battery_line::battery_line;
use super::smc_first_read as first_read;
use super::smc_link::{Link, LinkError, Told};
use super::smc_report::{self as report, Button};
use super::smc_shared::Shared;
use super::smc_window;
use crate::hardware::broker::acpi::power_key;
use crate::sys::boot_log;

/// Turns one step takes: the two parts of smc_rounds.rs ending at once,
/// the next command, and one over.
const TURNS_MAX: usize = 4;

enum Service {
    New,
    Held(Held),
    Off,
}

struct Held {
    link: Link<AscWindow>,
    button: Button,
    /// The shared buffer, where its page is mapped.
    shared: Option<Shared>,
    /// The first reading was said.
    said: bool,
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
            Some((regs, memory)) => Service::Held(Held {
                link: Link::wake(regs, memory, now).within(smc_window::region()),
                button: Button::default(),
                shared: None,
                said: false,
            }),
            None => Service::Off,
        };
    }
    let Service::Held(held) = &mut *service else { return };
    if let Err(e) = turns(held, now) {
        *service = Service::Off;
        boot_log::ok("SMC", why(e));
    }
}

fn turns(held: &mut Held, now: u64) -> Result<(), LinkError> {
    let Held { link, button, shared, said } = held;
    for _ in 0..TURNS_MAX {
        let told = link.step(now)?;
        if let (Some(asked), Some(shared)) = (link.asked(), shared.as_ref()) {
            boot_log::ok("SMC", first_read::info(asked, || shared.info()).text());
        }
        match told {
            Told::Nothing => break,
            Told::Up => {
                boot_log::ok("SMC", "up; its keys are read, none is written");
                boot_log::ok("SMC", first_read::buffer(link.buffer()).text());
                *shared = link.placed().and_then(Shared::map);
                if shared.is_some() {
                    link.ask_infos();
                }
            }
            Told::Battery => {
                let now_ms = crate::sys::clock::since_boot_ms();
                report::battery(|k| link.got(k), now_ms);
                report::heat(|k| link.got(k), now_ms);
                if !core::mem::replace(said, true) {
                    say(link);
                }
            }
            Told::LidButton => {
                report::lid_button(button, |k| link.got(k), power_key::lid, power_key::press)
            }
        }
    }
    Ok(())
}

fn say(link: &Link<AscWindow>) {
    let got = |k| link.got(k);
    let lines = [Some(battery_line(got)), first_read::silent(got), first_read::heat(got)];
    lines.iter().flatten().for_each(|line| boot_log::ok("SMC", line.text()));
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
