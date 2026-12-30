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

//! The checks of a boot, driven as the loader drives them, and what the
//! display shows of them.

use boot_screen_proofs::display::boot::ledger::{calibrate, live, settle, version_seen};
use boot_screen_proofs::display::boot::ledger::{IMAGE, MEASURE, PROOF, ROLLBACK, SIGNATURE};
use boot_screen_proofs::display::boot::stage::StageStatus::{Running, Success, Unchecked};
use boot_screen_proofs::display::text::Text;
use boot_screen_proofs::screen::Shot;

pub fn nap(ms: u64) {
    std::thread::sleep(std::time::Duration::from_millis(ms));
}

pub fn start() {
    calibrate(|us| std::thread::sleep(std::time::Duration::from_micros(us as u64)));
    live::start();
}

fn value(i: usize) -> Text {
    match i {
        MEASURE => Text::new().hex(&[0x6f, 0x1c, 0x3a, 0x9e, 0x52, 0xd7, 0x08, 0xb4, 0xe1]),
        SIGNATURE => Text::new().push(b"Ed25519 + ML-DSA-65"),
        ROLLBACK => version_seen(14, 14, false),
        PROOF => Text::new().hex(&[0x9e, 0x0d, 0x44, 0xb1, 0x7a, 0xc3, 0xf2, 0x08, 0x5d]),
        _ => Text::new().size(23_400_000),
    }
}

/// Check `i` runs and passes.
pub fn pass(i: usize) {
    live::event(i, Running);
    live::note(i, value(i));
    live::event(i, Success);
}

/// A boot where every check passes, or the rollback floor is left out.
pub fn boot(floor: bool) {
    start();
    for i in [MEASURE, SIGNATURE, PROOF] {
        pass(i);
    }
    if floor {
        pass(ROLLBACK);
    } else {
        live::note(ROLLBACK, Text::new().push(b"14, no TPM floor"));
        live::event(ROLLBACK, Unchecked);
    }
    pass(IMAGE);
    settle();
}

/// Which of the five squares at 1920x1080 are the cyan of a passed check.
pub fn squares(s: &Shot) -> [bool; 5] {
    core::array::from_fn(|i| s.at(1222, 676 + 32 * i as u32) == 0x0066_FFFF)
}
