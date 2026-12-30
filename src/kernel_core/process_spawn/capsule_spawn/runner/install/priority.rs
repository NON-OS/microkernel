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

//! `for_capsule`: starts input, display, packet, NIC, storage path and USB
//! host capsules in the High band and all others in Normal; the band lists and
//! why each parks when idle are kept here.

use super::priority_vm::{INTERACTIVE_VM, STORAGE_PATH_VM};
use crate::process::core::Priority;
use crate::services::registry::displays::DISPLAYS;
use crate::services::registry::nics;
use crate::services::registry::usb_hosts::USB_HOSTS;

/// Capsules on the pointer/keyboard -> compositor -> scanout path; the
/// display drivers that scan out are every name in `displays.rs`.
///
/// Each one parks in the kernel when it has nothing to do (`mk_irq_wait`,
/// `mk_input_event_wait`, `mk_ipc_recv_from` with a timeout), so the band is
/// empty whenever the desktop is idle. `select_by_priority` also skips the
/// running process, so a band holding a single runnable member always falls
/// through to `Normal` on the next switch - a promoted capsule that spun
/// would cost half the CPU, never all of it.
const INTERACTIVE: [&str; 3] = ["driver.ps2_kbd0", "input_router", "compositor"];

/*
 * Capsules that move a frame between the card and TCP: the card drivers
 * (registry/nics.rs) and the stack, which is where acknowledgements are
 * made. They park the same way (`mk_irq_wait`, `mk_ipc_recv_from` with a
 * timeout), so the band stays empty on an idle network. In the Normal band a
 * wake queued behind every runnable capsule, and a capture of a 92 KB page
 * load showed a median of 230 ms between the acknowledgements of the guest, which
 * set the pace of every slow-start round.
 *
 * `net.sockets` and `net.tcp` stay Normal: they wait for a connection by
 * yielding in a loop, and two of those in this band could hold it for a whole
 * connect timeout.
 */
const PACKET_PATH: [&str; 1] = ["net.core"];

/*
 * The disk drivers. Each waits in `mk_ipc_recv_from` with no timeout and
 * sleeps on its interrupt while a request is out, so the band stays empty on
 * an idle disk. In the Normal band, a Linux guest with every CPU busy (a model
 * answering on four threads) kept a driver off the CPU past its request
 * budget, and a model load died on a read that a disk had long finished.
 */
const STORAGE_PATH: [&str; 9] = [
    "driver.virtio_blk0",
    "driver.virtio_blk1",
    "driver.virtio_blk2",
    "driver.virtio_blk3",
    "driver.ahci0",
    "driver.nvme0",
    "driver.usb_msc0",
    "driver.sdhci0",
    "driver.ufs0",
];

/*
 * The USB host controllers (registry/usb_hosts.rs). driver.usb_msc0 above
 * moves every sector of a stick through its host, a call at a time, and
 * waits on it: the host in the Normal band left a High storage driver
 * waiting behind every runnable capsule. At boot, with the packages being
 * checked on every CPU, its calls went past their wait, and a stick
 * already bound was let go and lost the boot disk. A host parks the same
 * way (`mk_ipc_recv_from` with a timeout, `mk_irq_wait` while a transfer
 * is out), so the band stays empty on an idle bus.
 */
/// Scheduling band a freshly installed capsule starts in.
pub(super) fn for_capsule(name: &str) -> Priority {
    let bands: [&[&str]; 5] =
        [&INTERACTIVE, &INTERACTIVE_VM, &PACKET_PATH, &STORAGE_PATH, &STORAGE_PATH_VM];
    let banded = bands.iter().any(|band| band.contains(&name)) || USB_HOSTS.contains(&name);
    if DISPLAYS.contains(&name) || banded || nics::NICS.iter().any(|(card, _)| *card == name) {
        Priority::High
    } else {
        Priority::Normal
    }
}
