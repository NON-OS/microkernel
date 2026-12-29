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
//! The boot apps held until they are first opened (open_rule.rs), and their
//! start when the desktop shell asks for a window of one: the same boot
//! spawn, under the boot name, run from the drain of the instance queue in
//! the context of init.

use spin::Mutex;

use super::held_list::HeldList;
use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;
use crate::services::lifecycle::CapsuleState;

#[derive(Clone, Copy)]
struct Held {
    prefix: &'static str,
    name: &'static str,
    spawn_fn: fn() -> Result<(), SpawnError>,
    state_fn: fn() -> &'static CapsuleState,
}

static HELD: Mutex<HeldList<Held>> = Mutex::new(HeldList::new());

/// Free memory now, in bytes.
pub(super) fn free_bytes() -> u64 {
    crate::memory::phys::allocator::phys_total_free_frames() as u64 * 4096
}

/// Keep the boot app `name` until it is first opened.
pub(super) fn hold(
    prefix: &'static str,
    name: &'static str,
    spawn_fn: fn() -> Result<(), SpawnError>,
    state_fn: fn() -> &'static CapsuleState,
) {
    HELD.lock().hold(name, Held { prefix, name, spawn_fn, state_fn });
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[").str(prefix.as_bytes()).str(b"] starts when first opened, ");
    l.dec(free_bytes() >> 20).str(b" MiB free").end();
}

/// Start the held app the shell opens as `service`: its pid, or 0 when its
/// spawn failed, and then it stays held, so the next open asks again under
/// its own name (held_list.rs). None when no app of that service is held,
/// and the window is a new instance as before.
pub(in crate::userspace::init) fn start_held(service: &[u8]) -> Option<u32> {
    let service = core::str::from_utf8(service).ok()?;
    let name = super::open_rule::boot_name(service)?;
    let held = HELD.lock().find(name)?;
    super::super::capsule_boot::boot(held.prefix, held.name, held.spawn_fn, held.state_fn);
    let pid = (held.state_fn)().pid();
    HELD.lock().started(name, pid);
    Some(pid)
}
