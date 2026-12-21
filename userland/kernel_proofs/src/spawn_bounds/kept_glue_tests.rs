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

//! Where the kernel asks the place again (from_vfs/load/child_kept.rs):
//! every child form attaches its place to the parent it installs under,
//! and every install asks it once the child is in the process table and
//! before its steps queue it to run (runner/install/place.rs). The
//! teardown takes either table the responsive way.

const PARENT: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs");
const PLACE: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/place.rs");
const SIGNED: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const LOCAL: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/local.rs");
const COPY: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs");
const CHILD: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs");
const FORMS: [(&str, &str); 3] = [
    ("copy", include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs")),
    ("local", include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs")),
    ("release", include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs")),
];
const TOOL: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_child.rs"
);
const LIMITS: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_limits.rs"
);
const HOLD: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/hold.rs");

fn at(text: &str, s: &str) -> usize {
    assert_eq!(text.matches(s).count(), 1, "{s}");
    text.find(s).unwrap_or(usize::MAX)
}

#[test]
fn every_install_asks_the_place_after_the_create_and_before_its_steps() {
    for (text, create, ask) in [
        (LOCAL, "create_installing(", "super::place::kept(params.parent)"),
        (COPY, "create_installing_copy(", "super::place::kept(params.parent)"),
    ] {
        let ask = at(text, &format!("match {ask}"));
        assert!(at(text, create) < ask, "{create}");
        let steps = text[ask..].find("finish((image, verdict), params, pid)").expect("the steps");
        let between = &text[ask..ask + steps];
        assert!(between.contains(".and_then(|()| ") && !between.contains(';'), "{between}");
        assert!(!text[..ask].contains("add_to_run_queue"), "nothing is queued before the ask");
    }
    // The signed form asks once its reply name is the child, so the
    // teardown of a refusal gives it back (reply_owner/refused_tests.rs).
    let adopt = ".map_err(|_| SpawnError::EndpointCollision)?;\n";
    let kept =
        "super::place::kept(params.on_behalf_of).and(super::parent_live::live(pid, parent))?;";
    let ask = at(SIGNED, &format!("{adopt}    {kept}\n"));
    assert!(at(SIGNED, "create_installing(") < ask && ask < at(SIGNED, "own_inboxes::register("));
    assert!(
        at(SIGNED, "let outcome = match finish((image, verdict), params, pid, parent) {")
            < at(SIGNED, "\nfn finish(")
    );
    assert!(!SIGNED[..ask].contains("add_to_run_queue"), "nothing is queued before the ask");
    assert!(PLACE.contains("if parent.into().is_none_or(AttestedParent::kept) {"));
    assert!(PLACE.contains("        Err(SpawnError::Killed)\n"));
    assert!(PARENT.contains("        self.1.is_none_or(super::from_vfs::Placed::kept)\n"));
    assert!(PARENT.contains("        Self(self.0, Some(place))\n"));
    assert_eq!(PARENT.matches(", None))").count(), 2, "attest and own_process hold no place");
}

#[test]
fn every_child_form_installs_under_the_parent_with_its_place() {
    let hold = at(CHILD, "    let hold = super::child_limits::check(parent.pid())?;\n");
    let placed = at(CHILD, "    let parent = parent.placed(hold.placed());\n");
    assert!(hold < placed);
    assert!(placed < at(CHILD, "spawn_verified_as(&spec, &trust, now_ms, Some(parent),"));
    for (form, text) in FORMS {
        let hold = at(text, "    let hold = super::child_limits::check(parent.pid())?;\n");
        let placed = at(text, "    let parent = parent.placed(hold.placed());\n");
        assert!(hold < placed, "{form}");
        assert!(!text.contains("_hold"), "{form}: the hold lives to the end");
        let start = text.find("start(parent,").or(text.find("        parent,\n    };"));
        assert!(start.is_some_and(|s| placed < s), "{form}: installed under the placed parent");
    }
    assert!(TOOL.contains("let parent = live.parent.ok_or(EPERM)?.placed(place.placed());"));
    assert!(at(TOOL, "placed(place.placed())") < at(TOOL, "start_at(parent, admitted,"));
}

#[test]
fn the_teardown_takes_each_table_the_responsive_way() {
    assert!(LIMITS.contains("    crate::smp::lock_responsive(&PENDING).forget(pid);\n"));
    assert!(HOLD.contains("    crate::smp::lock_responsive(&LEDGER).forget(pid);\n"));
    assert!(!LIMITS.contains("PENDING.lock().forget") && !HOLD.contains("LEDGER.lock().forget"));
}
