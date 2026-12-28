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
//! The last check before the handoff: the memory left once the kernel and
//! the copies handed to it are in place holds what the system takes, or
//! the person is told on the screen how much this machine has and how much
//! it needs, and nothing starts.

extern crate alloc;

use alloc::format;
use nonos_boot::boot::fatal_reset;
use nonos_boot::display::show_error_screen;
use nonos_boot::loader::room::{least_mib, room};
use nonos_boot::log::logger::log_error;
use uefi::prelude::*;

pub(super) fn hold_or_stop(st: &mut SystemTable<Boot>) {
    let Some((ram, free)) = room(st.boot_services()) else { return };
    let Some(least) = least_mib(ram, free) else { return };
    let reason = format!("Too little memory: {ram} MiB here, {least} MiB needed");
    log_error("memory", &reason);
    show_error_screen(reason.as_bytes());
    fatal_reset(st, "too little memory");
}
