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

//! The one walk for the boot disk, group by group (boot_groups.rs) in the
//! order the block layer asks. A group the census and its driver say holds
//! nothing is passed over (boot_class.rs); any other is asked, and the walk
//! ends at the first disk it cannot decide. So no disk is kept past one
//! that may yet turn out to be the boot disk, and nothing waits on a timer.

use super::boot_class::{group_class, Census, Driver, GroupClass};
use super::boot_groups::{count, group, Group};
use super::boot_off::{told, Why};
use super::boot_row::row;
use super::boot_row_rule::RowClass as Row;
use super::boot_rule::asks;
use super::booted::{from_usb, partition};
use super::census::census;
use super::end_slot::ended;
use super::found::Found;
use super::gave_up::gave_up;
use super::gpt::{Extent, Places};
use super::refusal::of_caller;
use super::wait::refused_now;
use super::{backend::Backend, BlockDeviceError};

/// A disk, where its store and plan lie, and its tools partition.
pub(super) type Layout = (Backend, Places, Option<Extent>);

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
    let usb = boot.as_ref().map_or_else(from_usb, |b| b.usb);
    let mut other = None;
    for i in 0..count() {
        let Some(g) = group(i) else { continue };
        if !asks(g.usb(), usb) {
            continue;
        }
        let census = census(i, &g);
        match group_class(census, driver(i, &g)) {
            GroupClass::Skip => continue,
            GroupClass::Unknown { terminal: false } => return Outcome::Pending(None),
            GroupClass::Unknown { terminal: true } => {
                let why = if census == Census::Departed { Why::Departed } else { Why::DriverEnded };
                return Outcome::Off(told(why, &g, ended(i)));
            }
            GroupClass::Ask => {}
        }
        // The driver asked, as it was before the walk asked any of its disks.
        let at_start = g.state.generation();
        let serving = || g.state.is_alive() && g.state.generation() == at_start;
        for b in g.rows().filter(|&b| !super::data_drive::is_data_drive(b)) {
            match row(b, boot.as_ref(), serving) {
                Row::Keep((p, t)) => return Outcome::Match((b, p, t)),
                Row::Other((p, t)) => {
                    other.get_or_insert((b, p, t));
                }
                Row::NotIt => {}
                Row::Empty => return Outcome::Off(told(Why::NoPlaces, &g, None)),
                Row::Unread(e) if of_caller(e) => return Outcome::Caller(e),
                Row::Unread(e) => {
                    let Found::Refused(e) = Found::of(e) else { return Outcome::Pending(None) };
                    refused_now();
                    gave_up(b, e);
                    return Outcome::Pending(Some(e));
                }
            }
        }
        // A controller its driver served has left without a match: the
        // boot disk may have been on it.
        if census == Census::Departed {
            return Outcome::Off(told(Why::Departed, &g, None));
        }
    }
    Outcome::NoBootDisk(other)
}

fn driver(i: usize, g: &Group) -> Driver {
    if !g.built {
        return Driver::NotBuilt;
    }
    if g.state.is_alive() {
        return Driver::Alive;
    }
    ended(i).map_or(Driver::NotYet, |e| Driver::Ended(e.end))
}
