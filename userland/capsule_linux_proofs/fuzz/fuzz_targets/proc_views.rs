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

//! /proc as the personality makes it from the view of the family (file/made/
//! proc, as it ships), on a family, its descriptor tables, its address
//! spaces and a path, all from the input (proc_check.rs). Whatever the
//! path, naming it ends, a directory lists only plain names and a link is
//! never empty; a pid is only ever its plain decimal; the maps of a process are
//! one well-formed line per region, in address order; fdinfo, the mount
//! files and /proc/sys are well-formed lines; a path is on the mount whose
//! point holds it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::file::made::proc::{fds, mounts, names, sysctl};
use nonos_capsule_linux_proofs::linux::file::made::proc_check::{family, lines_ok, maps_ok};
use nonos_capsule_linux_proofs::linux::file::made::synth::Node;

fn plain(name: &[u8]) -> bool {
    !name.is_empty() && !name.contains(&b'/') && name != b"." && name != b".."
}

fuzz_target!(|data: &[u8]| {
    let (view, path) = family(data);
    for p in &view.procs {
        assert!(maps_ok(p), "maps malformed");
        for f in &p.fds {
            let keys = ["pos:\t", "flags:\t0", "mnt_id:\t"];
            let info = fds::info(p, f.fd).expect("an open descriptor with no fdinfo");
            assert!(lines_ok(&info, |l| keys.iter().any(|k| l.starts_with(k))), "fdinfo");
        }
    }
    assert!(lines_ok(&mounts::mounts(), |l| l.split(' ').count() == 6));
    assert!(lines_ok(&mounts::mountinfo(), |l| l.split(' ').count() == 10));
    assert!(lines_ok(&mounts::filesystems(), |l| l.split('\t').count() == 2));

    let parts: Vec<&[u8]> = path.split(|c| *c == b'/').filter(|p| !p.is_empty()).collect();
    match names::node(&view, &parts) {
        Some(Node::Dir(names)) => assert!(names.iter().all(|n| plain(n)), "a name not plain"),
        Some(Node::Link(to)) => assert!(!to.is_empty(), "an empty link"),
        _ => {}
    }
    if let Some(out) = sysctl::content(&parts) {
        assert!(
            lines_ok(&out, |l| !l.is_empty()) && out.iter().filter(|c| **c == b'\n').count() == 1
        );
    }
    for p in &parts {
        if let Some(n) = names::number(p) {
            assert_eq!(n.to_string().as_bytes(), *p, "a pid not in plain decimal");
        }
    }
    let at = [&b"/"[..], &path[..path.len().min(64)]].concat();
    let (id, _, _) = mounts::of(&at);
    let point = mounts::MOUNTS.iter().find(|m| m.0 == id).expect("a mount not in the table").2;
    let holds =
        at.starts_with(point.as_bytes()) && matches!(at.get(point.len()), None | Some(b'/'));
    assert!(point == "/" || holds, "{at:?} is not on {point}");
});
