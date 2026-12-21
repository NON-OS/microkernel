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

//! A copy is counted by its slot until its spawn returns, and by its attest
//! record and its marked table entry from the end of its install
//! (admitted_copies/live.rs). Both have to land before the slot is given
//! back, or a copy in that gap is counted by neither and the limit can be
//! passed. So the slot is held by a name, never `_` (which drops it at
//! once), over the whole install, and the install creates the marked entry
//! and records the attestation before it returns.

const CHILD: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs"
);
const INSTALL: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs");

#[test]
fn the_slot_is_held_over_the_whole_install() {
    let take =
        CHILD.find("let _slot = copies::take(&measured)").expect("the slot taken under a name");
    let install = CHILD.find("spawn_copy_install(&image, &verdict, &params)").expect("the install");
    assert!(take < install, "the slot is taken before the install");
    assert!(!CHILD.contains("let _ = copies::take"), "a slot bound to _ is given back at once");
    assert!(
        !CHILD[take..].contains("drop(_slot)"),
        "the slot is given back before the install returns"
    );
}

#[test]
fn the_install_marks_and_records_the_copy_before_it_returns() {
    let create = INSTALL.find("create_installing_copy(").expect("the marked table entry");
    let finish = INSTALL
        .find(".and_then(|()| finish((image, verdict), params, pid))")
        .expect("the install's steps");
    let record = INSTALL
        .find("record_attested(pid, measurement, caps, authority)")
        .expect("the attestation");
    let queued = INSTALL.find("crate::sched::add_to_run_queue(pid);").expect("the run queue");
    assert!(create < finish, "the entry is in the table before the install's steps run");
    assert!(record < queued, "the copy is attested before it can run, and before run returns");
}
