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

//! A scene for the cuts of a few calls: a fresh volume brought to a state
//! unrecorded, then the calls under test recorded request by request, and
//! every cut of them mounted and handed to a check.

use std::collections::HashMap;

use super::plan::State;
use super::tree::read_tree;
use super::volume::{forget_reclaim, restart, KEY, SECTORS};
use crate::disk::{self, after_cut, Cut, Disk, Event, Sector};
use crate::fs::blockfs::{self, BlockFsMount};

pub struct Scene {
    pub base: HashMap<u64, Sector>,
    pub events: Vec<Event>,
}

/// Format, run `setup` unrecorded, then record `act`.
pub fn scene(setup: impl FnOnce(&mut BlockFsMount), act: impl FnOnce(&mut BlockFsMount)) -> Scene {
    restart(Disk { sectors: SECTORS, ..Disk::default() });
    let mut mount = blockfs::format(&KEY, [7; 16]).expect("format");
    forget_reclaim(&mount);
    setup(&mut mount);
    let base = disk::take().image;
    disk::install(Disk {
        sectors: SECTORS,
        image: base.clone(),
        events: Vec::new(),
        ..Disk::default()
    });
    act(&mut mount);
    Scene { base, events: disk::take().events }
}

/// Every cut of the recorded calls, three draws each, mounted: `check` gets
/// the cut, the mount and the tree it reads. The cuts that failed, by why.
pub fn every_cut(
    s: &Scene,
    seed: u64,
    check: impl Fn(&mut BlockFsMount, &State) -> Result<(), String>,
) -> (usize, Vec<String>) {
    let (mut count, mut failed) = (0, Vec::new());
    for at in 0..=s.events.len() {
        for draw in 0..3 {
            let cut = Cut { at, seed: seed ^ ((at as u64) << 8) ^ draw, torn: false };
            count += 1;
            let image = after_cut(&s.base, &s.events, cut);
            restart(Disk { sectors: SECTORS, image, events: Vec::new(), ..Disk::default() });
            let judged =
                blockfs::mount(&KEY).map_err(|e| format!("mount: {e:?}")).and_then(|mut m| {
                    forget_reclaim(&m);
                    let got = read_tree(&m).map_err(|e| format!("read: {e:?}"))?;
                    check(&mut m, &got)
                });
            if let Err(e) = judged {
                failed.push(format!("{cut:?}: {e}"));
            }
        }
    }
    (count, failed)
}
