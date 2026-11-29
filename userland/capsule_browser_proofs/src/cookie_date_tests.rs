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

//! Cookie dates: the three formats servers send all read, and a date that
//! does not exist is no date.

use crate::browser::cookie::civil::unix;
use crate::browser::cookie::date::cookie_date;

#[test]
fn the_three_date_formats_servers_use_all_read() {
    let want = unix(2015, 10, 21, 7, 28, 0);
    assert_eq!(want, Some(1_445_412_480));
    assert_eq!(cookie_date("Wed, 21 Oct 2015 07:28:00 GMT"), want, "RFC 1123");
    assert_eq!(cookie_date("Wednesday, 21-Oct-15 07:28:00 GMT"), want, "RFC 850");
    assert_eq!(cookie_date("Wed Oct 21 07:28:00 2015"), want, "asctime");
    assert_eq!(cookie_date("Thu, 01 Jan 1970 00:00:00 GMT"), Some(0));
}

#[test]
fn a_date_that_does_not_exist_is_no_date() {
    for bad in [
        "",
        "tomorrow",
        "Wed, 31 Feb 2015 07:28:00 GMT",
        "21 Oct 2015",
        "Wed, 21 Oct 2015 25:00:00",
    ] {
        assert_eq!(cookie_date(bad), None, "{bad}");
    }
    assert_eq!(cookie_date("Sat, 29 Feb 2020 00:00:00 GMT"), unix(2020, 2, 29, 0, 0, 0));
}
