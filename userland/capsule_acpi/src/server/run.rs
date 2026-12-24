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

//! The loop of the capsule: a request when one comes, the SCI between them. The
//! receive waits a few milliseconds at most, so an SCI is served within
//! that of its arrival even when no one asks anything.

use super::protocol::MAX;
use super::reply::answer;
use super::sci::serve;
use crate::boot::Acpi;
use alloc::vec;
use nonos_libc::{ipc_recv_from, ipc_reply, recv_ready};

const SERVICE_PORT: u64 = 4530;
const RECV_MS: u64 = 10;

pub fn run(mut acpi: Acpi) -> ! {
    let mut buf = vec![0u8; MAX];
    loop {
        let mut sender = 0u32;
        let got = ipc_recv_from(SERVICE_PORT, &mut buf[..], RECV_MS, &mut sender, None);
        if recv_ready(got) && sender != 0 {
            let out = answer(&mut acpi, &buf[..got as usize], sender);
            let _ = ipc_reply(sender, &out);
        }
        serve(&mut acpi);
        super::sci::catch_up(&mut acpi);
        crate::ec::retry(&mut acpi);
        crate::power::tick(&mut acpi.power, &mut acpi.aml, &mut acpi.host);
        crate::buttons::tick(&mut acpi.buttons, &mut acpi.aml, &mut acpi.host);
        crate::cooling::tick(&mut acpi.cooling, &mut acpi.aml, &mut acpi.host);
        // The heat rides on the power word, which goes again when it changes.
        let heat = crate::power::heat::heat(acpi.cooling.zones.iter().map(|z| &z.w));
        if heat != acpi.power.heat {
            acpi.power.heat = heat;
            crate::power::send(&mut acpi.power);
        }
        crate::dpower::tick(&mut acpi);
        crate::apei::tick(&mut acpi.apei);
        crate::typec::tick(&mut acpi);
        crate::hotplug::tick(&mut acpi);
        crate::hotplug::native::tick(&mut acpi);
        crate::dpower::wake_tick(&mut acpi);
        let _ = crate::power::off::serve(&mut acpi);
    }
}
