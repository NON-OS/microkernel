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

//! A window under another opaque one: its presents repaint nothing, so no
//! composite maps the buffers it shows. Each still comes back to it once
//! replaced, over the real present, hold and hand-back rules and a kernel
//! that moves a surface's count only for a process holding it mapped.

use std::collections::HashMap;

use crate::attach::SurfaceKernel;
use crate::damage::Rect;
use crate::scene::SceneTable;
use crate::scene_submit::submit_layer;
use crate::state::hand_back::{hand_back, ReleaseFence};
use crate::state::present_rule::present;
use crate::state::retire::Retiring;
use crate::sw_blitter::Surface;
use crate::swapchain::swapchain::Chain;
use crate::swapchain::swapchain_damage::Damage;
use crate::tests::scene::attach_kernel::FakeKernel;
use crate::tests::scene::frame_util::layer;

const OWNER: u32 = 7;
const Z: u32 = 2;
const BUFFERS: [u64; 2] = [100, 101];

#[derive(Default)]
struct Kernel {
    maps: FakeKernel,
    counts: HashMap<u64, u32>,
    short: bool,
}

impl SurfaceKernel for Kernel {
    fn attach(&mut self, handle: u64) -> Option<Surface> {
        if self.short {
            return None;
        }
        self.maps.attach(handle)
    }
    fn release(&mut self, handle: u64) -> bool {
        self.maps.release(handle)
    }
    fn short_of_memory(&self) -> bool {
        self.short
    }
}

impl ReleaseFence for Kernel {
    /// fence/release.rs: NotOwner for one that does not hold it mapped.
    fn signal(&mut self, handle: u64) -> bool {
        let holds = self.maps.mapped.contains(&handle);
        if holds {
            *self.counts.entry(handle).or_default() += 1;
        }
        holds
    }
}

fn kernel() -> Kernel {
    let mut k = Kernel::default();
    k.maps.live.extend(BUFFERS);
    k
}

#[test]
fn a_covered_window_keeps_getting_its_buffers_back() {
    let (mut k, mut scene, mut held) = (kernel(), SceneTable::new(), Retiring::new());
    let mut chain = Chain::new(2).expect("two");
    chain.adopt(0).expect("nothing shown yet");
    let mut l = layer(OWNER, 0, 0, 8, 8, Z);
    l.surface_handle = BUFFERS[0];
    submit_layer(&mut scene, l).expect("room");
    for turn in 0..6 {
        let (i, _) = chain.acquire().unwrap_or_else(|| panic!("turn {turn}: no buffer came back"));
        let counts = BUFFERS.map(|h| k.counts.get(&h).copied().unwrap_or(0));
        let r = Rect { x: 0, y: 0, width: 8, height: 1 };
        let old = present(&mut scene, OWNER, Z, BUFFERS[i], r).expect("our layer").old;
        chain.present(i, Damage { x: 0, y: 0, width: 8, height: 1 }, |j| counts[j]).expect("drawn");
        assert!(held.hold(old.expect("another buffer")));
        // The frame composes nothing: no buffer is in the attach cache.
        let shown = |h: u64| scene.layers().any(|l| l.surface_handle == h);
        held.release_unshown(shown, |h| hand_back(&mut k, false, h));
        for (j, h) in BUFFERS.iter().enumerate() {
            chain.fence(j, k.counts.get(h).copied().unwrap_or(0));
        }
    }
    assert!(k.maps.mapped.is_empty(), "each map made for a signal is let go");
}

#[test]
fn a_buffer_the_cache_maps_is_signalled_and_stays_mapped() {
    let mut k = kernel();
    assert!(k.attach(BUFFERS[0]).is_some());
    assert!(hand_back(&mut k, true, BUFFERS[0]));
    assert_eq!(k.counts[&BUFFERS[0]], 1);
    assert!(k.maps.mapped.contains(&BUFFERS[0]), "the cache still maps it");
}

#[test]
fn a_buffer_there_is_no_memory_to_map_stays_held_until_there_is() {
    let (mut k, mut held) = (kernel(), Retiring::new());
    k.short = true;
    assert!(held.hold(BUFFERS[0]));
    held.release_unshown(|_| false, |h| hand_back(&mut k, false, h));
    assert!(!held.is_empty() && k.counts.is_empty());
    k.short = false;
    held.release_unshown(|_| false, |h| hand_back(&mut k, false, h));
    assert!(held.is_empty());
    assert_eq!(k.counts[&BUFFERS[0]], 1);
}

#[test]
fn a_buffer_whose_owner_is_gone_is_done_with() {
    let mut k = kernel();
    k.maps.live.clear();
    assert!(hand_back(&mut k, false, BUFFERS[0]));
    assert!(k.counts.is_empty());
}
