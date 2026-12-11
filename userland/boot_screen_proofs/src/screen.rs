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

//! A host framebuffer that the GOP state of the loader points at. The state is global,
//! as it is in the loader, so one picture is drawn at a time.

use core::sync::atomic::Ordering;
use std::sync::Mutex;

use crate::display::gop::state::{
    FB_FORMAT_BGR, FB_HEIGHT, FB_INITIALIZED, FB_PTR, FB_SIZE, FB_STRIDE, FB_WIDTH,
};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// A drawn frame: ARGB pixels, row by row, `w` wide.
pub struct Shot {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u32>,
}

impl Shot {
    pub fn at(&self, x: u32, y: u32) -> u32 {
        self.px[(y * self.w + x) as usize] & 0x00FF_FFFF
    }
}

/// Run `draw` against a `w` by `h` framebuffer whose rows are `pad` pixels
/// longer than the picture, as GOP strides often are, and return what it
/// drew. The padding is checked untouched: nothing writes past a row.
pub fn shoot(w: u32, h: u32, pad: u32, draw: impl FnOnce()) -> Shot {
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    const FENCE: u32 = 0x00C0_FFEE;
    let stride = w + pad;
    let mut fb = vec![FENCE; (stride * h) as usize];
    FB_PTR.store(fb.as_mut_ptr() as u64, Ordering::SeqCst);
    FB_WIDTH.store(w, Ordering::SeqCst);
    FB_HEIGHT.store(h, Ordering::SeqCst);
    FB_STRIDE.store(stride, Ordering::SeqCst);
    FB_SIZE.store(u64::from(stride) * u64::from(h) * 4, Ordering::SeqCst);
    FB_FORMAT_BGR.store(true, Ordering::SeqCst);
    FB_INITIALIZED.store(true, Ordering::SeqCst);
    draw();
    FB_INITIALIZED.store(false, Ordering::SeqCst);
    FB_PTR.store(0, Ordering::SeqCst);
    let mut px = Vec::with_capacity((w * h) as usize);
    for row in fb.chunks(stride as usize) {
        px.extend_from_slice(&row[..w as usize]);
        assert!(row[w as usize..].iter().all(|&p| p == FENCE), "a pixel landed past the row");
    }
    Shot { w, h, px }
}
