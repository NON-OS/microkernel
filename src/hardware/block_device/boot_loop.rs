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

//! The one walk for the boot disk (boot_walk_rule.rs), over the groups of
//! this kernel (boot_groups.rs): what the census and its driver say of each
//! group, its disks asked as the walk comes to them, and what the end is
//! said and noted as.

use super::boot_class::{group_class, Census, Driver, GroupClass};
use super::boot_groups::{count, group, Group as Driven};
use super::boot_off::told;
use super::boot_row::{row, At};
use super::boot_rule::asks;
use super::boot_walk_rule::{walk_rule, Group, Step, Why};
use super::booted::{from_usb, partition};
use super::census::census;
use super::end_slot::ended;
use super::found::Found;
use super::gave_up::gave_up;
use super::wait::refused_now;
use super::{backend::Backend, BlockDeviceError};

/// A disk, where its store and plan lie, and its tools partition.
pub(super) type Layout = (Backend, super::gpt::Places, Option<super::gpt::Extent>);

pub(super) enum Outcome {
    /// The boot disk.
    Match(Layout),
    /// A disk or group that may hold it cannot say now; the refusal when a
    /// driver refused the ask.
    Pending(Option<BlockDeviceError>),
    /// It can never be found this boot.
    Off(Why),
    /// The caller may not ask; says nothing of any disk.
    Caller(BlockDeviceError),
    /// Every group answered and none holds it: the first other NONOS disk.
    NoBootDisk(Option<Layout>),
}

/// The walk, its end noted for the desktop (disk_state.rs).
pub(super) fn walk() -> Outcome {
    let end = steps();
    super::disk_state::note(&end);
    end
}

fn steps() -> Outcome {
    let boot = partition();
    let boot = boot.as_ref();
    let usb = boot.map_or_else(from_usb, |b| b.usb);
    let groups = (0..count())
        .filter_map(|i| group(i).map(|g| (i, g)))
        .filter(|(_, g)| asks(g.usb(), usb))
        .map(|(i, g)| {
            let census = census(i, &g);
            let class = group_class(census, driver(i, &g));
            // A group whose driver cannot say yet has none of its disks
            // asked, so a search its driver reports is said here.
            if matches!(class, GroupClass::Unknown { terminal: false }) {
                g.reporter().into_iter().for_each(super::said::report);
            }
            // The driver asked, as it was before the walk asked its disks;
            // only one whose empty units are final may say so (boot_groups.rs).
            let (state, at_start, wire) = (g.state, g.state.generation(), g.empty_final());
            let serving = move || wire && state.is_alive() && state.generation() == at_start;
            let rows = g.rows().filter(|&b| !super::data_drive::is_data_drive(b));
            let rows = rows.map(move |b| (b, row(b, boot, serving)));
            Group { at: (i, g), class, departed: census == Census::Departed, rows }
        });
    match walk_rule(groups, boot.is_some()) {
        Step::Match(b, (p, t)) => Outcome::Match((b, p, t)),
        Step::Pending(None) => Outcome::Pending(None),
        Step::Pending(Some((b, e))) => {
            let Found::Refused(e) = Found::of(e) else { return Outcome::Pending(None) };
            refused_now();
            gave_up(b, e);
            Outcome::Pending(Some(e))
        }
        Step::Off(why, (i, g)) => Outcome::Off(told(why, &g, ended(i, g.state.pid()))),
        Step::Caller(e) => Outcome::Caller(e),
        Step::NoBootDisk(other) => Outcome::NoBootDisk(other.map(|(b, (p, t)): (_, At)| (b, p, t))),
    }
}

fn driver(i: usize, g: &Driven) -> Driver {
    if !g.built {
        return Driver::NotBuilt;
    }
    // Read before the liveness check, which clears it once the driver left.
    let spawned = g.state.pid();
    if g.state.is_alive() {
        return Driver::Alive;
    }
    ended(i, spawned).map_or(Driver::NotYet, |e| Driver::Ended(e.end))
}
