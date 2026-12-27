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

//! Which brought-up controller one capsule instance serves. Each is tried in
//! `rank::try_order`; what a namespace holds is known only once its
//! controller is up, so the choice is made from how each try went. Pure, so
//! the host proofs hold it.

/// How bringing one controller up went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The bring-up failed; nothing of it is held.
    Failed,
    /// Up, but its namespace got no I/O queue (none, empty, or a format the
    /// driver does not serve): the driver gives it back (main.rs).
    NoIo,
    /// Up with an I/O queue on a non-empty namespace.
    Io,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Serve the controller at this index of the tries.
    Serve(usize),
    /// Fail this attempt so the bring-up schedule tries again.
    Retry,
}

/// How one controller's try went, and whether its namespace carries NONOS
/// (the store or the disk plan magic where they start).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Try {
    pub cache: bool,
    pub outcome: Outcome,
    pub nonos: bool,
}

/// No later controller can change the choice: a disk that carries NONOS is
/// up with I/O.
pub const fn settled(t: Try) -> bool {
    !t.cache && matches!(t.outcome, Outcome::Io) && t.nonos
}

/// The controller to serve. A disk that carries NONOS comes first; while
/// `may_wait` (the bring-up schedule has room for another attempt), a disk
/// that failed may be the NONOS one answering late, so the attempt is tried
/// again rather than a blank disk served; past that, a disk with I/O before
/// a cache module, as before.
pub fn choose(tries: &[Try], may_wait: bool) -> Choice {
    let first = |want: &dyn Fn(&Try) -> bool| tries.iter().position(want);
    let io = |t: &Try| t.outcome == Outcome::Io;
    if let Some(i) = first(&|t| io(t) && t.nonos && !t.cache).or(first(&|t| io(t) && t.nonos)) {
        return Choice::Serve(i);
    }
    let failed_disk = first(&|t| !t.cache && t.outcome == Outcome::Failed).is_some();
    if may_wait && failed_disk {
        return Choice::Retry;
    }
    if let Some(i) = first(&|t| !t.cache && io(t)) {
        return Choice::Serve(i);
    }
    if failed_disk {
        return Choice::Retry;
    }
    if let Some(i) = first(&|t| io(t)) {
        return Choice::Serve(i);
    }
    match first(&|t| t.outcome == Outcome::NoIo) {
        Some(i) => Choice::Serve(i),
        None => Choice::Retry,
    }
}
