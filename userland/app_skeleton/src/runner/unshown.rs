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

//! A window whose frames have gone unshown for long, its input unread,
//! says so and why on one line (unshown_rule.rs).

use nonos_libc::mk_uptime_ms;

use crate::app::App;

use super::boot::BootedApp;
use super::hide_steps::waits_for_frame;
use super::unshown_rule::{last, UNSHOWN_MS};

pub(super) fn unshown<A: App>(booted: &mut BootedApp<A>) {
    let read = !waits_for_frame(booted.primed, booted.minimized);
    if !booted.unshown.due(read, mk_uptime_ms()) {
        return;
    }
    let why = last().map_or(&b"not known"[..], |w| w.words());
    let line = crate::log_line::Line::new(b"APP")
        .text(booted.manifest.title)
        .text(b": no frame shown for ")
        .num(UNSHOWN_MS)
        .text(b" ms, its input unread: ")
        .text(why);
    let _ = crate::log_line::say(&line);
}
