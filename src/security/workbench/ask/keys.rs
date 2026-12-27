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

//! The keyboards whose keys answer a code, and each key event weighed
//! against the ask that stands.

use core::sync::atomic::Ordering::SeqCst;

use super::lifecycle::{expire, missed, settle};
use super::screen::redraw;
use super::state::{now_ms, Asks, Verdict, ASKING, ASKS, HELD};
use crate::security::workbench::rule::answer::{self, Route, Step};

/// The endpoints of the keyboard drivers whose keys answer a code: PS/2,
/// USB HID, I2C HID, SPI HID and virtio-input, each a wire from a keyboard
/// the person is at.
///
/// Left out on purpose, and to stay out unless the threat model changes:
/// - Bluetooth (driver.bt_usb0). A keyboard paired over the air may be one
///   across the room, or one an attacker paired; the person cannot tell
///   from the typing of the code that they typed it.
/// - The own posts of the kernel, poster 0. Its scripted injector posts as
///   the kernel, and so would a synthetic keyboard the kernel forwarded.
///   Where the only keyboard is one of those (the synthetic keyboard of
///   Hyper-V, and the VMBus capsule that will carry it) consent is
///   unavailable: it fails closed, as on a screen a display driver holds.
///
/// The processes are resolved when a code is shown and compared by thread
/// group on every key. A driver restarted while a code is shown is a new
/// process the ask does not know: its keys are dropped, and the ask can
/// only lapse. It is never resolved again mid-ask.
pub(super) const KEYBOARDS: [&str; 6] = [
    "driver.ps2_kbd0",
    "driver.usb_hid0",
    "driver.i2c_hid0",
    "driver.i2c_hid1",
    "driver.spi_hid0",
    "driver.virtio_input0",
];

/// The processes serving the keyboard endpoints now; 0 for one not served.
pub(super) fn keyboards() -> [u32; KEYBOARDS.len()] {
    let mut out = [0u32; KEYBOARDS.len()];
    for (slot, name) in out.iter_mut().zip(KEYBOARDS) {
        *slot = crate::services::registry::lookup_service(name).map_or(0, |ep| ep.pid);
    }
    out
}

/// Whether the kernel keeps this key event (input_ring post_stamped):
/// `poster` is the thread group of the posting process, 0 for the own posts
/// of the kernel. With no code shown and no answer key held it answers
/// without the lock.
pub fn takes(kind: u16, code: u32, poster: u32) -> bool {
    if kind != answer::KIND_KEY_DOWN && kind != answer::KIND_KEY_UP {
        return false;
    }
    if !ASKING.load(SeqCst) && HELD.load(SeqCst) == 0 {
        return false;
    }
    let mut asks = crate::smp::lock_responsive(&ASKS);
    expire(&mut asks);
    let asking = matches!(asks.pending.as_ref().map(|p| p.verdict), Some(Verdict::Asking));
    let trusted = poster != 0 && asks.keyboards.contains(&poster);
    let (route, held) = answer::route(trusted, kind, code, asking, HELD.load(SeqCst));
    HELD.store(held, SeqCst);
    match route {
        Route::Pass => false,
        Route::Drop => true,
        Route::Answer => {
            typed(&mut asks, code);
            true
        }
    }
}

/// One key press into the shown ask.
fn typed(asks: &mut Asks, code: u32) {
    let Some(p) = asks.pending.as_mut() else { return };
    let approved = match answer::edit(p.entry, code) {
        Step::Typing(e) => {
            if e != p.entry {
                p.entry = e;
                redraw(p);
            }
            return;
        }
        Step::Submit(e) => answer::agrees(e, p.code),
        Step::Cancel => false,
    };
    if approved {
        p.verdict =
            Verdict::Approved { until_ms: now_ms().saturating_add(answer::APPROVAL_STANDS_MS) };
    } else {
        p.verdict = Verdict::Declined;
        missed(asks);
    }
    settle(asks);
}
