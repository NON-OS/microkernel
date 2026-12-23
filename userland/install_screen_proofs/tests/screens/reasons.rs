// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Every reason an install has for writing no toolchains, with the longest
//! figures it can give. Each list goes from one variant to the next by a
//! match on all of them, so a new one does not compile until it is here.

use nonos_disk::{NoTools, SinkError, ToolsError, ToolsRefusal};
use nonos_toolchain_bundle::{BundleError, RegionError};

/// The widest a status, a sector and an entry of a bundle can be here.
const STATUS: i64 = i32::MIN as i64;
const AT: u64 = u32::MAX as u64;

/// `first` and all that `next` gives after it.
fn all<T: Copy>(first: T, next: fn(T) -> Option<T>) -> Vec<T> {
    std::iter::successors(Some(first), |&at| next(at)).collect()
}

fn refusals() -> Vec<ToolsRefusal> {
    use ToolsRefusal::*;
    all(Unmeasured(STATUS), |at| match at {
        Unmeasured(_) => Some(OtherKernel),
        OtherKernel => Some(KeptUnknown),
        KeptUnknown => Some(TargetUncoded),
        TargetUncoded => Some(SharesKept),
        SharesKept => None,
    })
}

fn errors() -> Vec<ToolsError> {
    use ToolsError::*;
    all(List(STATUS), |at| match at {
        List(_) => Some(Count),
        Count => Some(Bundle(63, BundleError::Reserved(u32::MAX))),
        Bundle(..) => Some(Region(RegionError::Overlap(63))),
        Region(_) => Some(TooLarge { needed: 999 << 30, have: 6 << 30 }),
        TooLarge { .. } => Some(Read(63, STATUS)),
        Read(..) => Some(Root(63)),
        Root(_) => Some(Sink(SinkError(i32::MIN))),
        Sink(_) => Some(Outside { offset: AT }),
        Outside { .. } => Some(Mismatch { lba: AT }),
        Mismatch { .. } => Some(Overflow),
        Overflow => None,
    })
}

pub fn every_reason() -> Vec<NoTools> {
    use NoTools::*;
    let kinds = all(Unlisted, |at| match at {
        Unlisted => Some(TooSmall),
        TooSmall => Some(NoPartition),
        NoPartition => Some(Refused(ToolsRefusal::OtherKernel)),
        Refused(_) => Some(RefusedAtCopy(ToolsRefusal::OtherKernel)),
        RefusedAtCopy(_) => Some(Unread(ToolsError::Overflow)),
        Unread(_) => None,
    });
    let each = |kind| match kind {
        Refused(_) => refusals().into_iter().map(Refused).collect(),
        RefusedAtCopy(_) => refusals().into_iter().map(RefusedAtCopy).collect(),
        Unread(_) => errors().into_iter().map(Unread).collect(),
        Unlisted | TooSmall | NoPartition => vec![kind],
    };
    kinds.into_iter().flat_map(each).collect()
}
