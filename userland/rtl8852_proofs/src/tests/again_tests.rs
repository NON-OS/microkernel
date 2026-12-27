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
//! A radio that did not come up is brought up again after a rest that grows
//! to a bound and never runs out; a board the driver cannot run is not.

use crate::again::{next_rest, retries, AGAIN_FIRST_MS, AGAIN_MAX_MS};
use crate::stage::Stage;

#[test]
fn a_failed_start_is_tried_again_with_a_growing_bounded_rest() {
    let mut rest = next_rest(None);
    let mut rests = vec![rest];
    for _ in 0..200 {
        rest = next_rest(Some(rest));
        rests.push(rest);
    }
    assert_eq!(rests[..3], [AGAIN_FIRST_MS, AGAIN_FIRST_MS * 2, AGAIN_FIRST_MS * 4]);
    assert!(rests.windows(2).all(|w| w[1] >= w[0]) && rests.iter().all(|&r| r <= AGAIN_MAX_MS));
    assert_eq!(*rests.last().unwrap(), AGAIN_MAX_MS);
    assert_eq!(next_rest(Some(u64::MAX)), AGAIN_MAX_MS);
}

#[test]
fn every_stage_but_a_board_it_cannot_run_is_tried_again() {
    use Stage::*;
    for s in
        [NotClaimed, PowerFailed, FirmwareFailed, NoDma, EfuseFailed, NoStationAddress, ChipInit]
    {
        assert!(retries(s), "{s:?}");
    }
    assert!(!retries(Ready) && !retries(NoAirPath));
}
