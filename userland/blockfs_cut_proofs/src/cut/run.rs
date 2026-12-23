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

//! One workload run over the recording disk: the disk after format, every
//! request after it, which requests each call sent, and the tree after
//! each call. The live tree is read back after every call and must be the
//! tree the call promised, so a cut is judged against what the volume really
//! did, not against a guess.

use std::collections::HashMap;

use super::plan::{plan, State, Step};
use super::tree::read_tree;
use super::volume::{forget_reclaim, reclaim, restart, KEY, SECTORS};
use crate::disk::{self, Disk, Event, Sector};
use crate::fs::blockfs::{self, BlockFsError, BlockFsMount, MODE_DIR, MODE_FILE};

pub struct Run {
    pub base: HashMap<u64, Sector>,
    pub events: Vec<Event>,
    /// The requests of call i: events[spans[i].0..spans[i].1].
    pub spans: Vec<(usize, usize)>,
    /// states[0] after format; states[i + 1] after call i returned.
    pub states: Vec<State>,
    /// Calls that returned with sectors still held, unsent.
    pub left_held: Vec<usize>,
    pub reclaims: usize,
}

fn call(mount: &mut BlockFsMount, step: &Step) -> Result<(), BlockFsError> {
    match step {
        Step::Mkdir(p) => blockfs::create_path(&KEY, mount, p, MODE_DIR).map(|_| ()),
        Step::Create(p) => blockfs::create_path(&KEY, mount, p, MODE_FILE).map(|_| ()),
        Step::Write(p, d) => blockfs::write_path(&KEY, mount, p, d),
        Step::Unlink(p) => blockfs::unlink_path(&KEY, mount, p),
    }
}

pub fn run(seed: u64, count: usize) -> Run {
    restart(Disk { sectors: SECTORS, ..Disk::default() });
    let uuid = seed.to_le_bytes().repeat(2).try_into().unwrap_or([0; 16]);
    let mut mount = blockfs::format(&KEY, uuid).expect("format");
    forget_reclaim(&mount);
    let base = disk::take().image;
    disk::install(Disk {
        sectors: SECTORS,
        image: base.clone(),
        events: Vec::new(),
        ..Disk::default()
    });
    let mut run = Run {
        base,
        events: Vec::new(),
        spans: Vec::new(),
        states: vec![State::new()],
        left_held: Vec::new(),
        reclaims: 0,
    };
    for (i, step) in plan(seed, count).iter().enumerate() {
        let start = disk::sent();
        let first = call(&mut mount, step);
        /* As the volume does (with_room): reclaim once on a refusal for room. */
        let done = match first {
            Err(BlockFsError::OutOfSpace) => {
                run.reclaims += 1;
                assert!(reclaim(&mount).expect("reclaim") > 0, "seed {seed}: no room at call {i}");
                call(&mut mount, step)
            }
            other => other,
        };
        assert!(done.is_ok(), "seed {seed}: call {i} {step:?}: {done:?}");
        let end = disk::sent();
        let want = step.after(run.states.last().expect("a state"));
        let live = read_tree(&mount).expect("live tree");
        if disk::sent() != end {
            run.left_held.push(i);
        }
        assert!(live == want, "seed {seed}: the live tree after call {i} is not the promised one");
        run.spans.push((start, end));
        run.states.push(want);
    }
    run.events = disk::take().events;
    run
}
