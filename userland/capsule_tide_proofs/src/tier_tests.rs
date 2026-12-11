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
//! The heap each class is given, and how each model is kept: the heap
//! holds the class models, windows and caches inside its free memory, a
//! model the class names is kept as it says, and a streamed model whose two
//! largest units overflow its window is refused.

use crate::keep::{keep, Keep};
use crate::sizing::{heap_bytes, model_bytes, SLACK_MIB};
use tide_engine::catalogue::MODELS;
use tide_engine::tiers::{Mode, CLASSES, RESERVE_MIB};

const MIB: u64 = 1 << 20;

#[test]
fn every_class_heap_fits_its_free_memory() {
    for c in &CLASSES {
        let (heap, models) = (heap_bytes(c).unwrap(), model_bytes(c).unwrap());
        let caches = c.agents_resident as u64 * c.kv_mib * MIB;
        assert_eq!(heap, models + caches + SLACK_MIB * MIB, "{}", c.name);
        assert!(heap + (RESERVE_MIB - SLACK_MIB) * MIB <= c.free_mib * MIB, "{}", c.name);
    }
    const _: () = assert!(SLACK_MIB < RESERVE_MIB, "the slack comes out of the reserve");
}

#[test]
fn a_model_the_class_names_is_kept_as_it_says() {
    let entry = |tier: &str| MODELS.iter().find(|e| e.tier == tier).unwrap();
    let c8 = &CLASSES[1];
    assert_eq!(keep(Some(c8), entry("coder-7b"), 0), Keep::Held, "held whatever the room");
    assert_eq!(keep(Some(c8), entry("r1-qwen-7b"), u64::MAX), Keep::Streamed(384 * MIB));
    assert_eq!(keep(Some(c8), entry("qwen3-0.6b"), 5), Keep::Room(5), "not the class's");
    assert_eq!(keep(None, entry("coder-7b"), 7), Keep::Room(7));
    for c in &CLASSES {
        for m in c.members {
            let k = keep(Some(c), entry(m.tier), 0);
            assert_eq!(k.holds(u64::MAX), m.mode == Mode::Held, "{} {}", c.name, m.tier);
        }
    }
}

#[test]
fn holding_and_windows() {
    assert!(Keep::Room(10).holds(10) && !Keep::Room(10).holds(11));
    assert!(Keep::Held.holds(u64::MAX) && !Keep::Streamed(u64::MAX).holds(1));
    let w = Keep::Streamed(384 * MIB);
    assert!(w.window_fits(192 * MIB), "two units of 192 MiB fill 384");
    assert!(!w.window_fits(192 * MIB + 1), "a larger unit is refused, never paged");
    assert!(!w.window_fits(u64::MAX), "no overflow");
    assert!(Keep::Held.window_fits(u64::MAX) && Keep::Room(0).window_fits(u64::MAX));
}

#[test]
fn the_agents_are_shared_among_the_members() {
    use crate::sizing::shares;
    assert_eq!(shares(4, 1), [4]);
    assert_eq!(shares(8, 2), [4, 4]);
    assert_eq!(shares(64, 3), [22, 21, 21]);
    assert_eq!(shares(1, 3), [1, 1, 1], "every member runs at least one");
    assert!(shares(5, 0).is_empty());
    for c in &CLASSES {
        let s = shares(c.agents, c.members.len());
        assert_eq!(s.iter().sum::<usize>(), c.agents as usize, "{}", c.name);
    }
}
