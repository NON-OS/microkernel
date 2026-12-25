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

//! A window the kernel has no memory to map: it is not dropped as a window
//! whose app is gone is, the other windows go on being drawn, the log is
//! told once, and the window is drawn as soon as memory frees.

use super::attach_kernel::*;
use super::attach_rig::*;
use crate::attach::short_note::{note, SHOWN, WAITING};
use crate::attach::{AttachCache, SurfaceKernel, MAX_ATTACH};
use crate::damage::DamageAccumulator;
use crate::scene::{Layer, SceneTable};
use crate::sw_blitter::Surface;
use crate::visible::{visible_layers, REAP_THRESHOLD};

/// The proofs' kernel, with the surfaces it has no memory to map.
#[derive(Default)]
struct Short {
    kernel: FakeKernel,
    no_memory: Vec<u64>,
    last_short: bool,
}

impl SurfaceKernel for Short {
    fn attach(&mut self, handle: u64) -> Option<Surface> {
        self.last_short = self.no_memory.contains(&handle);
        match self.last_short {
            true => None,
            false => self.kernel.attach(handle),
        }
    }

    fn release(&mut self, handle: u64) -> bool {
        self.kernel.release(handle)
    }

    fn short_of_memory(&self) -> bool {
        self.last_short
    }
}

/// The owners of the layers one composite draws.
fn drawn(scene: &mut SceneTable, cache: &mut AttachCache, k: &mut Short) -> Vec<u32> {
    let mut acc = DamageAccumulator::new();
    let mut out = [(Layer::default(), Surface::default(), None); MAX_ATTACH];
    let n = visible_layers(scene, cache, k, &mut acc, &mut out);
    out[..n].iter().map(|(l, _, _)| l.owner_pid).collect()
}

/// Ten windows, the last of which the kernel cannot map.
fn ten(k: &mut Short) -> SceneTable {
    let (mut scene, mut acc) = (SceneTable::new(), DamageAccumulator::new());
    for owner in 1..=10 {
        open(&mut scene, &mut acc, owner, (owner * 20, owner * 10, 200, 150));
        k.kernel.live.insert(u64::from(owner));
    }
    k.no_memory.push(10);
    scene
}

#[test]
fn a_window_short_of_memory_waits_and_the_others_are_drawn() {
    let mut k = Short::default();
    let mut scene = ten(&mut k);
    let mut cache = AttachCache::new();
    let mut said = Vec::new();
    for _ in 0..REAP_THRESHOLD * 3 {
        assert_eq!(drawn(&mut scene, &mut cache, &mut k), (1..=9).collect::<Vec<_>>());
        said.extend(cache.memory_note());
    }
    assert_eq!(scene.layers().count(), 10, "the window that waits is kept, not reaped");
    assert_eq!(said, [WAITING], "the log is told once, not every frame");
    // Memory frees: the window is drawn, and the log says so once.
    k.no_memory.clear();
    for _ in 0..3 {
        assert_eq!(drawn(&mut scene, &mut cache, &mut k), (1..=10).collect::<Vec<_>>());
        said.extend(cache.memory_note());
    }
    assert_eq!(said, [WAITING, SHOWN]);
}

#[test]
fn a_window_whose_app_is_gone_is_still_reaped() {
    let mut k = Short::default();
    let mut scene = ten(&mut k);
    k.no_memory.clear();
    k.kernel.live.remove(&10);
    let mut cache = AttachCache::new();
    for _ in 0..REAP_THRESHOLD {
        let _ = drawn(&mut scene, &mut cache, &mut k);
        assert_eq!(cache.memory_note(), None, "a gone window is not a want of memory");
    }
    assert_eq!(scene.layers().count(), 9);
}

#[test]
fn the_log_is_told_on_each_change_only() {
    assert_eq!(note(0, false), None);
    assert_eq!(note(1, false), Some(WAITING));
    assert_eq!(note(3, true), None);
    assert_eq!(note(0, true), Some(SHOWN));
}
