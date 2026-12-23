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

//! A tools copy cut off before any one of its writes, as power lost there
//! leaves the target, gives a partition the kernel serves nothing from:
//! the list is zero until the last write. Over the region of an earlier
//! install the same holds once the clear of its list has landed, and
//! before that the earlier region is untouched and still whole.

#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/tools_run.rs"]
mod tools_run;
#[path = "common/tools_served.rs"]
mod tools_served;
#[path = "common/tools_stick.rs"]
mod tools_stick;
#[path = "common/tools_target.rs"]
mod tools_target;

use nonos_toolchain_bundle::RegionError;
use tools_run::{copy, FIRST, SECTORS};
use tools_served::served;
use tools_stick::stick;
use tools_target::Target;

fn writes_of_a_whole_copy() -> usize {
    let mut t = Target::new(FIRST + SECTORS);
    copy(&mut stick(), &mut t).expect("the copy");
    t.writes().len()
}

#[test]
fn a_copy_cut_off_before_any_write_serves_nothing() {
    let records = stick().records();
    let whole = writes_of_a_whole_copy();
    for k in 0..whole {
        let mut t = Target::new(FIRST + SECTORS);
        t.writes_left = Some(k);
        assert!(copy(&mut stick(), &mut t).is_err(), "cut before write {k}");
        let got = served(&t.disk, FIRST, SECTORS, &records);
        assert_eq!(got, Err(RegionError::Magic), "cut before write {k}");
    }
}

#[test]
fn a_copy_over_an_earlier_region_serves_nothing_once_its_list_is_cleared() {
    let records = stick().records();
    let whole = writes_of_a_whole_copy();
    let mut earlier = Target::new(FIRST + SECTORS);
    copy(&mut stick(), &mut earlier).expect("the earlier copy");
    for k in 0..whole {
        let mut t = Target::new(FIRST + SECTORS);
        t.disk.written = earlier.disk.written.clone();
        t.writes_left = Some(k);
        assert!(copy(&mut stick(), &mut t).is_err(), "cut before write {k}");
        let got = served(&t.disk, FIRST, SECTORS, &records);
        if k == 0 {
            assert_eq!(got.expect("the earlier list"), ["go", "llvm", "rust"]);
        } else {
            assert_eq!(got, Err(RegionError::Magic), "cut before write {k}");
        }
    }
}
