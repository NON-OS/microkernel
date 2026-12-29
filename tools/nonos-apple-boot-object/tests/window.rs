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

//! A kernel the execute window cannot hold is told apart from one it can,
//! at the byte, and the desktop kernel is one it can.

use nonos_apple_boot_object::exec_window::EXEC_WINDOW;
use nonos_apple_boot_object::kernel_load::{Layout, Segment, Unplaceable, BLOCK, MAX_LOADS};
use nonos_apple_boot_object::window_fit::fits_window;
use nonos_apple_boot_object::{compose, Refusal, Trust, PUBLIC_LEN};

const STAGE: u64 = 0xA_C000;

fn kernel(footprint: u64) -> Layout {
    let virt_min = 0x4008_0000;
    let segments = [Segment::default(); MAX_LOADS];
    Layout { segments, count: 1, virt_min, entry: virt_min, footprint }
}

#[test]
fn the_last_byte_of_the_window_is_the_bound() {
    let most = EXEC_WINDOW - 0x1000 - STAGE - (BLOCK - 1) - 0x8_0000;
    assert!(fits_window(&kernel(most), STAGE));
    assert!(!fits_window(&kernel(most + 1), STAGE));
    assert!(!fits_window(&kernel(most), STAGE + 1));
    assert!(!fits_window(&kernel(u64::MAX), STAGE));
}

/// The footprint of the desktop kernel built on 29 Dec 2026.
#[test]
fn the_desktop_kernel_fits() {
    assert!(fits_window(&kernel(0xA99_0000), STAGE));
}

#[test]
fn compose_refuses_what_the_stage_could_not_run() {
    let mldsa65 = Box::new([0; PUBLIC_LEN]);
    let trust = Trust { ed25519: [0; 32], mldsa65, attest_root: [1; 32], floor: 0 };
    let kernel = include_bytes!("fixture/kernel.elf");
    let past = compose(&[0x11], EXEC_WINDOW - BLOCK, kernel, &trust);
    assert_eq!(past, Err(Refusal::PastWindow));
    let unread = compose(&[0x11], STAGE, &kernel[..kernel.len() / 2], &trust);
    assert_eq!(unread, Err(Refusal::Unplaceable(Unplaceable::Segment)));
}
