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

//! An update of a disk with a tools partition cut off before any one of
//! its writes, as power lost there leaves the disk, still reads as one an
//! update keeps; the kernel serves no bundle of the older release from the
//! first write on, and none of the newer until the list lands whole; run
//! again, the update finishes, reads back, and the newer bundles are
//! served (adr/0024, update).

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/newer.rs"]
mod newer;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_keep.rs"]
mod tools_keep;
#[path = "common/tools_listed.rs"]
mod tools_listed;
#[path = "common/tools_served.rs"]
mod tools_served;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;
#[path = "common/tools_target.rs"]
mod tools_target;
#[path = "common/tools_update.rs"]
mod tools_update;

use mem_disk::MemDisk;
use nonos_disk::Keep::Ready;
use nonos_disk::{read_installed, verify, Installed};
use tools_listed::{served, unlisted};
use tools_stick::stick;
use tools_target::Target;
use tools_update::{kept, newer_stick, updating};

/// The update of `disk` with `writes_left`; the disk it leaves, and its
/// count of writes.
fn cut(disk: MemDisk, found: &Installed, writes_left: Option<usize>) -> (MemDisk, usize) {
    let mut t = Target::new(0);
    (t.disk, t.writes_left) = (disk, writes_left);
    let mut s = newer_stick();
    let mut u = updating(found, t, vec![], &mut s);
    let ended = install_run::run(&mut u, &mut s);
    let t = u.into_target().disk;
    assert_eq!(ended.is_ok(), writes_left.is_none(), "cut before write {writes_left:?}");
    let writes = t.writes().len();
    (t.disk, writes)
}

#[test]
fn an_update_cut_before_any_write_serves_nothing_old_and_runs_again() {
    let (disk, found) = kept();
    let (_, whole) = cut(disk, &found, None);
    assert!(whole > 8, "{whole} writes");
    let newer = vec!["go", "rust", "zig"];
    for k in 0..whole {
        let (mut disk, found) = kept();
        disk = cut(disk, &found, Some(k)).0;
        assert_eq!(read_installed(&mut disk), Ready(found), "cut before write {k}");
        let old = served(&disk, &found, &stick().records());
        assert_eq!(old.is_empty(), k > 0, "the older list until the first write, cut at {k}");
        let new = served(&disk, &found, &newer_stick().records());
        assert!(new == newer || (new.is_empty() && (k == 0 || unlisted(&disk, &found))), "{k}");
        let mut t = Target::new(0);
        t.disk = disk;
        let mut s = newer_stick();
        let mut again = updating(&found, t, vec![], &mut s);
        let receipt = install_run::run(&mut again, &mut s).expect("run again");
        let mut disk = again.into_target().disk.disk;
        assert!(verify(&mut disk, &receipt, &mut |_| {}).is_ok(), "read back after {k}");
        assert_eq!(served(&disk, &found, &newer_stick().records()), newer, "after {k}");
    }
}
