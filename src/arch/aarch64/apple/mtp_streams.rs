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

//! Which streams of the DART of MTP the boot log names: every one that was
//! kept as on or with a table, and the one MTP is given, also when it is off.

use crate::arch::aarch64::iommu::dart::left::{Held, Left};

/// Where more were on than are kept, the stream of MTP is named only if it
/// is one of those kept: of one that is not, nothing is said.
pub fn shown(left: &Left, own: u8) -> impl Iterator<Item = Held> + '_ {
    let kept = || left.held.iter().flatten().copied();
    let off = left.more == 0 && u32::from(own) < left.streams && kept().all(|h| h.stream != own);
    let own = off.then_some(Held { stream: own, tcr: 0, ttbr: None });
    own.into_iter().chain(kept())
}
