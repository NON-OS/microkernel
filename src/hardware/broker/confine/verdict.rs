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

//! What a claim on a described device comes to, from its `iommus` and the
//! unit's state. Pure, so the proofs run it over every case.

use crate::hardware::broker::described::DescribedIommus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Verdict {
    /// No `iommus`: nothing in the description puts it behind a unit.
    Unconfined,
    /// Attach every one of the device's streams, or none.
    Attach,
    Refuse(&'static [u8]),
}

/// Never `Unconfined` for a device the description puts behind a unit:
/// `Attach` only when every unit it names is in service (`in_service`) and
/// covers the stream named on it (`covered`). Several units serve one device
/// only when each can walk the tables of another (`shares`).
pub(super) fn verdict(
    iommus: &DescribedIommus,
    in_service: impl Fn(u32) -> bool,
    shares: impl Fn(u32) -> bool,
    covered: impl Fn(u32, u32) -> bool,
) -> Verdict {
    let entries = match iommus {
        DescribedIommus::None => return Verdict::Unconfined,
        DescribedIommus::Unreadable(why) => return Verdict::Refuse(why),
        DescribedIommus::Streams { .. } => iommus.entries(),
    };
    let Some(&(first, _)) = entries.first() else {
        return Verdict::Refuse(b"refused: iommus with no stream");
    };
    if entries.iter().any(|&(unit, _)| !in_service(unit)) {
        return Verdict::Refuse(b"refused: its IOMMU is not one in service");
    }
    let several = entries.iter().any(|&(unit, _)| unit != first);
    if several && entries.iter().any(|&(unit, _)| !shares(unit)) {
        return Verdict::Refuse(b"refused: behind IOMMUs that cannot share tables");
    }
    if entries.iter().any(|&(unit, sid)| !covered(unit, sid)) {
        return Verdict::Refuse(b"refused: a stream id its IOMMU does not cover");
    }
    Verdict::Attach
}
