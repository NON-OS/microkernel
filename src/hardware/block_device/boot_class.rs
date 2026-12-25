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

//! Whether the boot disk may lie behind one driver, pure, so `kernel_proofs`
//! holds it. A group is passed over only when it is known to hold nothing:
//! the census says its controller is not on this machine and no driver of
//! it runs, its driver is not in this kernel or was left out, or its driver
//! left saying it found nothing to serve. Init never starts a block driver twice
//! (supervisor/watch_rule.rs), so a driver that ended any other way never
//! comes back: its group stays undecided for the boot, and nothing behind
//! it is passed over.

/// What the device table says of the controller a driver serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Census {
    /// The table can still grow (ACPI first pass not done), and the
    /// controller is not in it yet.
    Open,
    /// Not on this machine.
    Absent,
    /// In the table, or a driver whose condition this kernel cannot read.
    Present,
    /// A function its driver held has left.
    Departed,
}

/// How a driver ended (process/exit/end_rule.rs), or why it never started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    /// No controller.
    Absent,
    /// A controller with no disk it can serve.
    Empty,
    GaveUp,
    /// Killed by a signal or a fault.
    Fault,
    Other(i32),
    /// Init may not run it: its signature, manifest or attestation was
    /// refused.
    Refused,
    /// Init left it out: the build, the profile or the person.
    LeftOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Driver {
    Alive,
    Ended(End),
    /// Not started yet, or its spawn failed for a reason that says
    /// nothing of the driver.
    NotYet,
    /// Not in this kernel.
    NotBuilt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupClass {
    /// Nothing behind it: go on to the next.
    Skip,
    /// Ask each of its disks.
    Ask,
    /// It may hold the boot disk and cannot say now; `terminal` when it
    /// never will this boot.
    Unknown { terminal: bool },
}

pub(super) fn group_class(census: Census, driver: Driver) -> GroupClass {
    use GroupClass::{Ask, Skip, Unknown};
    let nothing = |e| matches!(e, End::Absent | End::Empty);
    match (census, driver) {
        (_, Driver::NotBuilt | Driver::Ended(End::LeftOut)) => Skip,
        // A controller come after the census closed is still asked.
        (_, Driver::Alive) => Ask,
        (Census::Absent, _) => Skip,
        (Census::Open, Driver::Ended(_) | Driver::NotYet) => Unknown { terminal: false },
        (Census::Present, Driver::Ended(e)) if nothing(e) => Skip,
        (Census::Present | Census::Departed, Driver::Ended(_)) => Unknown { terminal: true },
        (Census::Present | Census::Departed, Driver::NotYet) => Unknown { terminal: false },
    }
}

/// `departed`: a function its driver held has left. `known`: this kernel
/// can read its spawn condition. `holds_now`: the condition holds in the
/// table now; `at_close`: it held when the census closed.
pub(super) fn census_of(
    departed: bool,
    known: bool,
    closed: bool,
    holds_now: bool,
    at_close: bool,
) -> Census {
    match (departed, known, closed) {
        (true, _, _) => Census::Departed,
        (false, false, _) => Census::Present,
        (false, true, false) if holds_now => Census::Present,
        (false, true, false) => Census::Open,
        (false, true, true) if at_close => Census::Present,
        (false, true, true) => Census::Absent,
    }
}
