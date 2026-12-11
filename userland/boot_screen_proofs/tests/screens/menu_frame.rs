// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The menu drawn whole on a host framebuffer, and what every frame of it
//! must hold.

use boot_screen_proofs::bootmenu::paint;
use boot_screen_proofs::loader::file::BootDevice;
use boot_screen_proofs::screen::{shoot, Shot};
use boot_screen_proofs::security::SecurityContext;

use crate::ink::{assert_inside, ground, inked_above};
use crate::modes::PAD;

pub fn machine() -> SecurityContext {
    SecurityContext {
        secure_boot_enabled: true,
        platform_key_present: true,
        signature_database_valid: true,
        hardware_rng_available: true,
        ed25519_health_ok: true,
        blake3_health_ok: true,
        production_keys_loaded: true,
        key_count: 2,
        measured_boot_active: true,
        tpm_counter_ok: true,
        umip_available: Some(true),
    }
}

pub fn menu(w: u32, h: u32, sel: usize, left: u32, sec: &SecurityContext) -> Shot {
    framed(w, h, sel, left, sec).0
}

/// The frame and the row its footer starts on.
pub fn framed(w: u32, h: u32, sel: usize, left: u32, sec: &SecurityContext) -> (Shot, u32) {
    let mut footer = 0;
    let shot = shoot(w, h, PAD, || footer = paint(sel, left, 10, sec, BootDevice::UsbStick));
    (shot, footer)
}

/// Everything above the footer keeps clear of the edges; the footer, a band
/// under a full-width rule by design, sits on screen below it.
pub fn assert_fits(name: &str, shot: &Shot, footer: u32) {
    let ink = inked_above(shot, &ground(shot.w, shot.h), footer).expect("the menu draws");
    assert_inside(name, shot, ink);
    assert!(ink.3 < footer, "{name}: the column runs into the footer");
    assert!(footer + 2 * (shot.h / 64) < shot.h, "{name}: the footer is off screen");
}
