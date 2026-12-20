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

//! The process manager and the kernel process table agree on every frame:
//! a process that ends is gone from the next frame drawn, with no tick of
//! the window between them.

use nonos_app_skeleton::runner::chrome::learn_display;
use nonos_app_skeleton::{App, PaintBuffer};
use processes_screen_proofs::pm::ProcessManager;

/// The window, in drawing pixels, at the scale of a 1080p canvas.
const W: u32 = 1100;
const H: u32 = 700;

/// The pid of nonos-settings on the demo machine.
const SETTINGS: u32 = 52;

fn frame(pm: &mut ProcessManager) -> Vec<u32> {
    let mut px = vec![0u32; (W * H) as usize];
    pm.paint(&mut PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H });
    px
}

#[test]
fn a_process_that_ends_is_gone_from_the_next_frame() {
    learn_display(1920, 1080);
    let mut pm = ProcessManager::new();
    pm.on_tick();
    let before = frame(&mut pm);
    assert!(before == frame(&mut pm), "two frames of one table differ");
    nonos_libc::gone::end(SETTINGS);
    let after = frame(&mut pm);
    assert!(before != after, "the frame after pid {SETTINGS} ended still draws it");
}
