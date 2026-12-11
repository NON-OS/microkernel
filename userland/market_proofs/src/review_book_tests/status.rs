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

//! Who may put a review, and the status each answer reads as.

use nonos_market_proto::status::{E_EXIST, E_INVAL, E_KEYREJECTED, E_NODATA, E_PERM};
use nonos_review::Refused;

use crate::reviews_book::NotPut;
use crate::reviews_status::{from_peer, status};

#[test]
fn only_the_running_city_may_put() {
    assert_eq!(from_peer(42, Some(42)), Ok(()));
    assert_eq!(from_peer(41, Some(42)), Err(E_PERM), "another process");
    assert_eq!(from_peer(42, None), Err(E_PERM), "the City is not running");
    assert_eq!(from_peer(0, Some(0)), Err(E_PERM), "the kernel names no sender");
}

#[test]
fn each_answer_reads_as_its_own_status() {
    assert_eq!(status(Ok(())), 0);
    assert_eq!(status(Err(NotPut::Refused(Refused::Signature))), E_KEYREJECTED);
    for r in [Refused::Length, Refused::Text, Refused::Time, Refused::Stars] {
        assert_eq!(status(Err(NotPut::Refused(r))), E_INVAL, "{r:?}");
    }
    assert_eq!(status(Err(NotPut::Unlisted)), E_NODATA);
    assert_eq!(status(Err(NotPut::Held)), E_EXIST);
}
