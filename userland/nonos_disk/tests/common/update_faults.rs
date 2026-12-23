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

//! An update of a disk with a tools partition run with one request failing,
//! held to what it may leave. Mounted beside `tools_update`, `tools_fault`,
//! `tools_listed` and what those are mounted beside.

use crate::tools_fault::{Fault, FaultDisk};
use crate::tools_listed::{served, unlisted};
use crate::tools_stick::Stick;
use crate::tools_update::{kept, newer_stick, updating};
use nonos_disk::Keep::Ready;
use nonos_disk::{read_installed, Installed, NoTools, Toolchains, ToolsRefusal};

/// The update with `fault`, run until it ends, and its disk: one that
/// stopped after its first write and before the list was settled has the
/// list cleared and the boot partition as it was; one that stopped before
/// its first write has taken none. A clear for a failed read stands only
/// where the stick failed it: a failure of the target ends the update.
pub fn run(fault: Option<Fault>, gates: Vec<Result<(), ToolsRefusal>>, mut s: Stick) -> FaultDisk {
    let stick_fails = s.refuse.is_some() || s.lie.is_some() || s.list_fails.is_some();
    let (disk, found) = kept();
    let esp = found.layout.esp;
    let before = disk.read_sectors(esp.first, 1);
    let mut u = updating(&found, FaultDisk::new(disk, None), gates, &mut s);
    /* Counted from the first step: the scan took its print before it. */
    let t = &mut u.target_mut().disk;
    (t.fault, t.counts) = (fault, [0; 3]);
    let ended = crate::install_run::run(&mut u, &mut s).map(|_| ());
    let toolchains = u.toolchains();
    let mut disk = u.into_target().disk;
    inside(&disk, &found, &format!("{fault:?}"));
    assert_eq!(read_installed(&mut disk.disk), Ready(found), "{fault:?}");
    match toolchains {
        Toolchains::Lost => {
            assert!(ended.is_err() && unlisted(&disk.disk, &found), "{fault:?}");
            assert_eq!(disk.disk.read_sectors(esp.first, 1), before, "{fault:?}");
        }
        Toolchains::Pending => assert!(ended.is_err() && disk.writes.is_empty(), "{fault:?}"),
        Toolchains::Copied => {
            let names = served(&disk.disk, &found, &newer_stick().records());
            assert_eq!(names, ["go", "rust", "zig"], "{fault:?}");
        }
        Toolchains::Cleared(NoTools::Unread(_)) if !stick_fails => panic!("{fault:?} cleared"),
        Toolchains::Cleared(_) | Toolchains::Without(_) => assert!(unlisted(&disk.disk, &found)),
    }
    disk
}

fn inside(disk: &FaultDisk, found: &Installed, why: &str) {
    let l = found.layout;
    let regions = [l.tools.expect("a tools partition"), l.store, l.esp];
    for &(lba, n) in &disk.writes {
        let held = regions.iter().any(|r| lba >= r.first && lba + n <= r.end());
        assert!(held, "a write at {lba} of {n} at {why}");
    }
}
