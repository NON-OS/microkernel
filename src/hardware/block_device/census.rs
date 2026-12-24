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

//! Which controllers this machine has, as the boot disk rule reads it. The
//! device table grows after init starts: the ACPI capsule publishes the
//! hosts only firmware names, an SD or eMMC host among them, in its first
//! pass (syscall/microkernel/acpi/platform_add.rs). So the census is closed
//! only once that pass is done, or once no capsule is left to do it; until
//! then a controller not seen yet may still come, and a group that waits on
//! one is not passed over. A controller that comes after the close is not
//! awaited, but a driver that serves one is still asked (boot_class.rs).

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use super::boot_class::{census_of, Census};
use super::boot_groups::{count, group, Group, MAX_GROUPS};
use super::boot_when::When;
use crate::hardware::inventory::{self, HardwareFamily};

static CLOSING: AtomicBool = AtomicBool::new(false);
static CLOSED: AtomicBool = AtomicBool::new(false);
/// The ACPI first pass wait of init ended with the capsule still to say.
static WAIT_OVER: AtomicBool = AtomicBool::new(false);
const _: () = assert!(MAX_GROUPS <= 32, "one bit per group in each mask");
/// One bit per group: its spawn condition held at the close.
static AT_CLOSE: AtomicU32 = AtomicU32::new(0);
/// One bit per group: a function its driver held has left.
static DEPARTED: AtomicU32 = AtomicU32::new(0);

/// The ACPI first pass is done (syscall/microkernel/acpi/first_pass.rs), or
/// this kernel has no capsule to do it: the device table is whole.
pub fn census_close() {
    if CLOSING.swap(true, Ordering::AcqRel) {
        return;
    }
    let bits = (0..count()).fold(0u32, |bits, i| match group(i) {
        Some(g) if holds_now(&g) => bits | bit(i),
        _ => bits,
    });
    AT_CLOSE.store(bits, Ordering::Release);
    CLOSED.store(true, Ordering::Release);
}

/// From init once its wait for the first pass ends (arch/acpi_capsule.rs).
/// A capsule never spawned, or one done already, closes the census now;
/// one still at work closes it when it says so, or when it is gone.
pub fn census_wait_over(spawned: bool) {
    if !spawned || crate::hardware::broker::acpi::first_pass::done() {
        return census_close();
    }
    WAIT_OVER.store(true, Ordering::Release);
}

/// A device left (broker/acpi/depart.rs, depart_record.rs) while `holder`
/// held it: marks the group whose driver that was and that serves `family`.
pub fn census_departed(family: HardwareFamily, holder: Option<u32>) {
    let Some(pid) = holder.filter(|&p| p != 0) else { return };
    for i in 0..count() {
        let Some(g) = group(i) else { continue };
        let serves = match g.when {
            When::Any(families) => families.contains(&family),
            When::Function(_) => family == HardwareFamily::StorageVirtioBlk,
            When::VmBus | When::Unknown => false,
        };
        if serves && g.state.pid() == pid {
            DEPARTED.fetch_or(bit(i), Ordering::AcqRel);
        }
    }
}

/// What the census says of group `i`.
pub(super) fn census(i: usize, g: &Group) -> Census {
    let departed = DEPARTED.load(Ordering::Acquire) & bit(i) != 0;
    let closed = closed();
    let at_close = AT_CLOSE.load(Ordering::Acquire) & bit(i) != 0;
    census_of(departed, g.when != When::Unknown, closed, !closed && holds_now(g), at_close)
}

fn closed() -> bool {
    if !CLOSED.load(Ordering::Acquire) && WAIT_OVER.load(Ordering::Acquire) && !acpi_alive() {
        census_close();
    }
    CLOSED.load(Ordering::Acquire)
}

/// The spawn plan condition of a group, read from the table now.
fn holds_now(g: &Group) -> bool {
    match g.when {
        When::Any(families) => families.iter().any(|&f| inventory::present(f)),
        When::Function(k) => inventory::count(HardwareFamily::StorageVirtioBlk) > k,
        When::VmBus => crate::arch::hv_vmbus_ready(),
        When::Unknown => false,
    }
}

fn bit(i: usize) -> u32 {
    u32::try_from(i).ok().and_then(|i| 1u32.checked_shl(i)).unwrap_or(0)
}

#[cfg(feature = "nonos-capsule-acpi")]
fn acpi_alive() -> bool {
    crate::userspace::capsule_acpi::shared_state().is_alive()
}

#[cfg(not(feature = "nonos-capsule-acpi"))]
fn acpi_alive() -> bool {
    false
}
