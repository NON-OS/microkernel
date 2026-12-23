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

//! The framebuffer's owner among the functions the walk found: the one
//! whose memory BAR or stolen memory holds the framebuffer whole.

use super::dma_pass::{DmaHw, MAX_WINDOWS};
use super::dma_plan::Endpoint;
use super::dma_scanout::inside_one;

/// The one function whose window holds the framebuffer whole; None when
/// none does or more than one does.
pub fn owner_of<H: DmaHw>(hw: &H, eps: &[Endpoint], fb: (u64, u64)) -> Option<Endpoint> {
    let mut found = None;
    for ep in eps {
        let mut w = [(0u64, 0u64); MAX_WINDOWS];
        let mut n = hw.bars(ep, &mut w[..MAX_WINDOWS - 1]).min(MAX_WINDOWS - 1);
        if let Some(stolen) = hw.stolen(ep) {
            w[n] = stolen;
            n += 1;
        }
        if inside_one(fb.0, fb.1, &w[..n]) {
            if found.is_some() {
                return None;
            }
            found = Some(*ep);
        }
    }
    found
}
