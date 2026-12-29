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

//! The walk for the boot disk over the driver groups, in the order the
//! block layer asks them (boot_loop.rs). Pure, so `kernel_proofs` holds it.
//!
//! A group known to hold nothing is passed over (boot_class.rs); any other
//! is asked, and the walk ends at the first group or disk it cannot decide.
//! So no disk is kept past one that may yet turn out to be the boot disk,
//! and nothing waits on a timer. Every group answered and none the boot
//! disk: the first other NONOS disk is the end.
//!
//! One disk is kept past a group that cannot say yet: when the loader named
//! its partition, the disk whose checked table holds that partition at its
//! index and extent, if it is the only disk asked that holds it and every
//! group and disk behind the waiting group can say (`early`). Anything else
//! waits as before.

use super::boot_class::GroupClass;
use super::boot_row_rule::RowClass;
use super::refusal::of_caller;
use super::BlockDeviceError as E;

/// Why the boot disk can never be found this boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Why {
    /// A driver it may lie behind ended and is never started again.
    DriverEnded,
    /// The disk the loader came from holds neither the store nor the plan.
    NoPlaces,
    /// A controller it may have been on has left.
    Departed,
}

/// One group as the walk reads it: `at` names it, `departed` when a
/// function its driver held has left, and `rows` gives its disks, each
/// asked only when the walk comes to it.
pub(super) struct Group<G, R> {
    pub at: G,
    pub class: GroupClass,
    pub departed: bool,
    pub rows: R,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step<B, P, G> {
    /// The boot disk.
    Match(B, P),
    /// A group or disk that may hold it cannot say now; the disk whose
    /// read failed, and how, when it was a disk.
    Pending(Option<(B, E)>),
    /// It can never be found this boot, behind group `G`.
    Off(Why, G),
    /// The caller may not ask; says nothing of any disk.
    Caller(E),
    /// Every group answered and none holds it: the first other NONOS disk.
    NoBootDisk(Option<(B, P)>),
}

/// `named`: the loader named the partition it came from, so a disk kept is
/// one that holds it (boot_row_rule.rs), never merely the first NONOS disk.
pub(super) fn walk_rule<B, P, G, R, I>(groups: I, named: bool) -> Step<B, P, G>
where
    I: IntoIterator<Item = Group<G, R>>,
    R: IntoIterator<Item = (B, RowClass<P>)>,
{
    let mut other = None;
    let mut groups = groups.into_iter();
    while let Some(g) = groups.next() {
        match g.class {
            GroupClass::Skip => continue,
            GroupClass::Unknown { terminal: false } if named => return early(groups),
            GroupClass::Unknown { terminal: false } => return Step::Pending(None),
            GroupClass::Unknown { terminal: true } => {
                let why = if g.departed { Why::Departed } else { Why::DriverEnded };
                return Step::Off(why, g.at);
            }
            GroupClass::Ask => {}
        }
        for (b, row) in g.rows {
            match row {
                RowClass::Keep(p) => return Step::Match(b, p),
                RowClass::Other(p) => {
                    other.get_or_insert((b, p));
                }
                RowClass::NotIt => {}
                RowClass::Empty => return Step::Off(Why::NoPlaces, g.at),
                RowClass::Unread(e) if of_caller(e) => return Step::Caller(e),
                RowClass::Unread(e) => return Step::Pending(Some((b, e))),
            }
        }
        // A controller its driver served has left without a match: the
        // boot disk may have been on it.
        if g.departed {
            return Step::Off(Why::Departed, g.at);
        }
    }
    Step::NoBootDisk(other)
}

/// Past a group that cannot say yet, with the loader's partition named: the
/// disk that holds it, when it is the one disk behind that holds it and
/// every group and disk there can say. A second disk that holds it, a disk
/// that cannot be read, a group that cannot say or has left, or no disk
/// that holds it: the walk waits for the group, as it did before.
fn early<B, P, G, R>(rest: impl Iterator<Item = Group<G, R>>) -> Step<B, P, G>
where
    R: IntoIterator<Item = (B, RowClass<P>)>,
{
    let mut found = None;
    for g in rest {
        match g.class {
            GroupClass::Skip => continue,
            GroupClass::Unknown { .. } => return Step::Pending(None),
            GroupClass::Ask if g.departed => return Step::Pending(None),
            GroupClass::Ask => {}
        }
        for (b, row) in g.rows {
            match row {
                RowClass::Keep(_) if found.is_some() => return Step::Pending(None),
                RowClass::Keep(p) => found = Some((b, p)),
                RowClass::Other(_) | RowClass::NotIt => {}
                RowClass::Empty | RowClass::Unread(_) => return Step::Pending(None),
            }
        }
    }
    found.map_or(Step::Pending(None), |(b, p)| Step::Match(b, p))
}
