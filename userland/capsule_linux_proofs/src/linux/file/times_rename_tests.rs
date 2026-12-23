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

//! The times utimensat set, through held/times.rs as it ships: a directory
//! renamed takes the times of what is under it along, and leaves a sibling
//! whose name only begins the same. One test: the table is one static.

use super::held_times::{of, renamed, set, Set};

#[test]
fn a_directory_renamed_takes_its_times_along() {
    let t = |ms: u64| Set { atime_ms: ms, mtime_ms: ms + 1, written_ms: ms + 2 };
    let at = |p: &[u8]| of(p).map(|s| s.atime_ms);
    set(b"/srv/d", t(10));
    set(b"/srv/d/f", t(20));
    set(b"/srv/d/sub/g", t(30));
    set(b"/srv/dx", t(40));
    renamed(b"/srv/d", b"/srv/e");
    assert_eq!(
        [at(b"/srv/e"), at(b"/srv/e/f"), at(b"/srv/e/sub/g")],
        [Some(10), Some(20), Some(30)]
    );
    assert_eq!(
        [at(b"/srv/d"), at(b"/srv/d/f"), at(b"/srv/d/sub/g")],
        [None, None, None],
        "left behind"
    );
    assert_eq!(at(b"/srv/dx"), Some(40), "a sibling moved");
}
