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

//! What one disk asked for the boot disk showed: the one the loader came
//! from, another NONOS disk, none, or a disk that could not be read now.

use super::backend::Backend;
use super::found::Found;
use super::gpt::{Booted, Extent, Places};
use super::identify::identify;
use super::said::say;
use super::seen::Seen;
use super::seen_line::line;
use super::BlockDeviceError;

pub(super) enum Row {
    /// The boot disk with its store or plan; with no partition named, the
    /// first NONOS disk.
    Keep(Places, Option<Extent>),
    /// A NONOS disk the loader did not come from.
    Other(Places, Option<Extent>),
    /// Not the boot disk: its size, block size or table says so, or it was
    /// read whole and holds neither structure.
    NotIt,
    /// The boot disk, read whole, with neither the store nor the plan.
    Empty,
    /// Its size, table, store or plan sector could not be read.
    Unread(BlockDeviceError),
}

/// Asks `b` and says what it showed. A read that failed is never taken for
/// a disk without NONOS: the sector it could not read may hold it.
pub(super) fn row(b: Backend, boot: Option<&Booted>) -> Row {
    let (found, seen) = identify(b, boot);
    say(b, &line(b, &seen));
    match (found, seen) {
        (Found::Layout { places, tools, boot: named }, _) if named || boot.is_none() => {
            Row::Keep(places, tools)
        }
        (Found::Layout { places, tools, .. }, _) => Row::Other(places, tools),
        (_, Seen::At { got, plan, boot: named, .. }) => {
            match got.err().or(plan.and_then(Result::err)) {
                Some(e) => Row::Unread(e),
                None if named => Row::Empty,
                None => Row::NotIt,
            }
        }
        (_, Seen::TooSmall(_) | Seen::NotFiveTwelve(_) | Seen::Crossed(_)) => Row::NotIt,
        (_, Seen::NoSize(e) | Seen::NoTable(_, e)) => Row::Unread(e),
    }
}
