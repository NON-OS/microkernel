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

//! Who may put a review, and the one status each answer reads as.

use nonos_market_proto::status::{E_EXIST, E_INVAL, E_KEYREJECTED, E_NODATA, E_PERM};
use nonos_review::Refused;

use super::book::NotPut;

/// Only the one service an op names may send it: the City puts reviews
/// from other machines, the shell asks for one written here. From any other
/// sender, or while that service is not running, it is refused with `E_PERM`.
pub fn from_only(sender: u32, service: Option<u32>) -> Result<(), i32> {
    (sender != 0 && service == Some(sender)).then_some(()).ok_or(E_PERM)
}

/// 0 for a review kept, or the errno its refusal reads as.
pub fn status(put: Result<(), NotPut>) -> i32 {
    match put {
        Ok(()) => 0,
        Err(NotPut::Refused(Refused::Signature)) => E_KEYREJECTED,
        Err(NotPut::Refused(_)) => E_INVAL,
        Err(NotPut::Unlisted) => E_NODATA,
        Err(NotPut::Held) => E_EXIST,
        Err(NotPut::Foreign) => E_PERM,
    }
}
