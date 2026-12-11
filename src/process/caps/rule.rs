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

//! The decisions of the capability core, with no lock, atomic or allocation: the
//! set a change gives a thread group, and the epoch a revoke moves a member
//! to. `reissue` and `epoch::advance` carry them out. No crate paths, so the
//! extraction includes this file as it is.

#[derive(Clone, Copy)]
pub(crate) enum Change {
    /// Add bits to the set of the group.
    Grant(u64),
    /// Remove bits from the group set and advance every epoch.
    Revoke(u64),
    /// Replace the set.
    Set(u64),
}

/// Why a change to the authority of a thread group did not fully go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// No signing key or boot session: no token could be minted.
    Unsigned,
    /// The epoch of a member is at its top; that member now holds nothing.
    EpochExhausted,
}

/// The set every member of the group holds after `change`, from `from`, the
/// bits of the PCB the change was asked for.
pub(crate) const fn new_set(from: u64, change: Change) -> u64 {
    match change {
        Change::Grant(mask) => from | mask,
        Change::Revoke(mask) => from & !mask,
        Change::Set(bits) => bits,
    }
}

/// Whether `change` advances the revocation epoch of every member.
pub(crate) const fn advances_epoch(change: Change) -> bool {
    matches!(change, Change::Revoke(_))
}

/// The epoch after `seen`, or none at the top: a wrapped epoch would make a
/// token minted before every revocation compare as current again.
pub(crate) const fn next_epoch(seen: u64) -> Option<u64> {
    seen.checked_add(1)
}

/// The new token binds of What one member: the epoch and the bits it holds.
#[derive(Clone, Copy)]
pub(crate) struct Issue {
    pub epoch: u64,
    pub held: u64,
    /// The epoch of the member was at its top; it holds nothing.
    pub exhausted: bool,
}

/// The issue of one member after `change` gave the group `set`. `current` is the
/// member epoch, and `advanced` what a revoke moved it to, none at the top.
/// A member whose epoch cannot advance holds nothing: a refused revoke never
/// leaves more authority than the revoke asked for.
pub(crate) const fn issue(set: u64, change: Change, current: u64, advanced: Option<u64>) -> Issue {
    if !advances_epoch(change) {
        return Issue { epoch: current, held: set, exhausted: false };
    }
    match advanced {
        Some(epoch) => Issue { epoch, held: set, exhausted: false },
        None => Issue { epoch: u64::MAX, held: 0, exhausted: true },
    }
}

/// The outcome of the group after one more member, from `so_far`. An exhausted
/// epoch is reported over a failed mint, and the first failed mint over
/// success, so the caller learns that a revoke left a member with nothing.
/// What the cells of a member hold once its new token is minted, or is not.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fate {
    /// The new token replaces the old one.
    Publish,
    /// A revoke could not mint: the old token is cleared, not left standing.
    Withdraw,
    /// A grant or set could not mint: the old token stands.
    Keep,
}

pub(crate) const fn fate(change: Change, minted: bool) -> Fate {
    if minted {
        Fate::Publish
    } else if advances_epoch(change) {
        Fate::Withdraw
    } else {
        Fate::Keep
    }
}

pub(crate) const fn settle(so_far: Result<(), Refusal>, exhausted: bool, minted: bool) -> Result<(), Refusal> {
    if exhausted {
        return Err(Refusal::EpochExhausted);
    }
    match so_far {
        Ok(()) if !minted => Err(Refusal::Unsigned),
        other => other,
    }
}
