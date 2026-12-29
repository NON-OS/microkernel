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

//! A plan for one of the disks, made by the planner the capsule uses.

use install_screen_proofs::install::state::{Prepared, State};
use nonos_blk_client::TargetDisk;
use nonos_disk::{Carried, Installed, Layout, NoTools, Plan, Planned, StoreImage, ENTROPY_BYTES};

use crate::machine::image;

const ENTROPY: [u8; ENTROPY_BYTES] = [0x5A; ENTROPY_BYTES];

fn carried() -> Carried {
    Carried {
        store: StoreImage::empty(),
        answers: None,
        programs: 3,
        left_out: 0,
        left_out_bytes: 0,
        skipped: 0,
        data: 0,
        data_left_out: 0,
        data_unread: 0,
        data_changed: 0,
        wallpapers: Default::default(),
    }
}

fn target(s: &State) -> TargetDisk {
    TargetDisk::new(&s.disks[s.selected]).expect("a target")
}

/// A plan to install on the selected disk of `s`.
pub fn planned(s: &mut State) {
    let device = s.disks[s.selected].device.expect("a target");
    let carried = carried();
    let plan = Plan::new(device.sectors, &image().as_disk_image(), carried.store.clone(), ENTROPY)
        .expect("a disk with room");
    let planned = Planned { plan, tools: None, without: Some(NoTools::Unlisted) };
    s.prepared = Some(Ok(Prepared { target: target(s), planned, carried }));
}

/// The plan of `s` made again with room set aside for the toolchains.
pub fn planned_with_tools(s: &mut State) {
    let Some(Ok(p)) = &mut s.prepared else { return };
    let sectors = p.planned.plan.layout.total_sectors;
    let store = p.carried.store.clone();
    let plan = Plan::with_tools(sectors, &image().as_disk_image(), store, ENTROPY);
    (p.planned.plan, p.planned.without) = (plan.expect("a disk with room"), None);
}

/// What a disk of `sectors` holds once NØNOS is installed on it.
pub fn installed(sectors: u64) -> Installed {
    let image = image();
    let plan = Plan::new(sectors, &image.as_disk_image(), StoreImage::empty(), ENTROPY);
    let plan = plan.expect("a disk with room");
    let layout: Layout = plan.layout;
    Installed { layout, disk: plan.ids.disk, partitions: plan.ids.partitions }
}

/// A plan to update the selected disk of `s`, keeping its data.
pub fn kept(s: &mut State) {
    let device = s.disks[s.selected].device.expect("a target");
    let carried = carried();
    let installed = installed(device.sectors);
    let plan = Plan::keep(&installed, &image().as_disk_image(), carried.store.clone(), ENTROPY)
        .expect("it fits where it was");
    let planned = Planned { plan, tools: None, without: Some(NoTools::NoPartition) };
    s.prepared = Some(Ok(Prepared { target: target(s), planned, carried }));
}

/// The update of `s` planned over a disk with room set aside for the
/// toolchains, whose list it clears for `why`.
pub fn cleared(s: &mut State, why: NoTools) {
    let Some(Ok(p)) = &mut s.prepared else { return };
    let store = p.carried.store.clone();
    let sectors = p.planned.plan.layout.total_sectors;
    let old = Plan::with_tools(sectors, &image().as_disk_image(), StoreImage::empty(), ENTROPY);
    let old = old.expect("a disk with room");
    let old = Installed { layout: old.layout, disk: old.ids.disk, partitions: old.ids.partitions };
    let plan = Plan::keep(&old, &image().as_disk_image(), store, ENTROPY);
    (p.planned.plan, p.planned.without) = (plan.expect("it fits where it was"), Some(why));
}
