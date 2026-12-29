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

//! A window whose present held its buffer with no release for long takes
//! a new binding by itself (unstick_rule.rs), and says so on one line.

use nonos_libc::mk_uptime_ms;

use crate::app::App;
use crate::clients::wm::WindowPlacement;
use crate::discover::Peers;

use super::boot::BootedApp;
use super::reopen::reopen;
use super::unstick_rule::HELD_MS;

pub(super) fn unstick<A: App>(booted: &mut BootedApp<A>, peers: &Peers, request_id: &mut u32) {
    if !booted.unstick.due(booted.binding.swap.held(), mk_uptime_ms()) {
        return;
    }
    let b = &booted.binding;
    let placement = WindowPlacement { x: b.x, y: b.y, width: b.width, height: b.height };
    let maximized = booted.maximized;
    let fresh = reopen(booted, peers, request_id, placement, maximized);
    let line = crate::log_line::Line::new(b"APP-REBIND")
        .text(booted.manifest.title)
        .text(b" buffer held with no release for ")
        .num(HELD_MS)
        .text(if fresh { b" ms: fresh buffers" } else { b" ms: no fresh buffers yet" });
    let _ = crate::log_line::say(&line);
}
