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

//! An open not answered yet is asked again a second apart, up to its bound.

use crate::bounds::NOT_YET_GAP_MS;
use crate::linux::net::routed::retry::{again, until};

#[test]
fn an_open_is_asked_again_a_second_apart_until_its_time_is_up_and_no_later() {
    for since in [0i64, 7_777, 1 << 40] {
        let end = until(since);
        let (mut now, mut tries) = (since, 1);
        while let Some(at) = again(end, now) {
            assert!(at > now && at <= end, "{since}: {now} -> {at}");
            assert!(at - now <= NOT_YET_GAP_MS as i64);
            (now, tries) = (at, tries + 1);
        }
        assert_eq!(now, end, "the last try is at the bound");
        assert_eq!(tries, 46, "one at the connect and one each second for 45 s");
        assert_eq!(again(end, end), None);
        assert_eq!(again(end, end + 1), None);
    }
}
