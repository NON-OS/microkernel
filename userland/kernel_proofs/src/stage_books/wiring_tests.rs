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

//! The broker load as the kernel wires it to the books (ADR 0004): the
//! installer alone stages, charged to the class and the account of the
//! parent it is attested for, never a pid; the parent bound by rule 4 at the
//! start and at step 11; and the child added under its parent only while
//! that parent is live, in the hold of the table that adds it (C2).

const KERNEL: &str = "../../src/";

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{KERNEL}{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|_| panic!("{path}"))
}

/// M1 of the hostile review: the staged route is behind `nonos-staged-load`;
/// without it the installer loads from the heap as on main, and the glue the
/// rest of the kernel calls does nothing.
#[test]
fn the_installer_alone_stages_and_only_behind_the_feature() {
    let handle = read("syscall/microkernel/capsule_load/handle.rs");
    let gate = handle.find("    #[cfg(feature = \"nonos-staged-load\")]\n    {").expect("the gate");
    let branch = &handle[gate..];
    let staged = branch.find("return super::staged::run(&req);").expect("the staged route");
    let broker = branch.find("caps::has(caller, Capability::SpawnBroker.bit())").expect("a broker");
    assert!(broker < staged && staged < branch.find("parent::before_copies(").expect("the heap"));
    let root = read("syscall/microkernel/capsule_load/mod.rs");
    for line in ["mod stage_bounds;", "mod staged;", "pub(crate) mod stage;"] {
        let at = root.find(&format!("\n{line}")).expect(line);
        assert!(root[..at].ends_with("#[cfg(feature = \"nonos-staged-load\")]"), "{line}");
    }
    let off = read("syscall/microkernel/capsule_load/stage_off.rs");
    for glue in ["orphan(_pid: u32) {}", "step_dying() {}", "check_reused(_pid: u32) {}"] {
        assert!(off.contains(&format!("pub(crate) fn {glue}")), "{glue}");
    }
}

/// The call is charged to the class and the account of the parent it is
/// attested for, never a pid, and the parent and its class read again at
/// step 11, the class refused if it changed (EPERM).
#[test]
fn the_staged_load_charges_the_parent_it_serves() {
    let call = read("syscall/microkernel/capsule_load/staged/call.rs");
    assert!(
        call.contains("let parent = parent::before_copies(req.on_behalf_of)?.ok_or(ERRNO_PERM)?;")
    );
    assert!(call.contains("class_of(crate::process::caps::bits(parent.pid()).ok_or(ERRNO_PERM)?)"));
    assert!(call.contains(".stage_account.token();"), "the account of the parent, by its name");
    let over = read("syscall/microkernel/capsule_load/staged/over_run.rs");
    assert!(over.contains("parent::after_copies(self.req.on_behalf_of, Some(self.call.parent))?;"));
    assert!(over
        .contains("if class_of(caps) != self.call.class {\n            return Err(ERRNO_PERM);"));
}

#[test]
fn attest_binds_the_parent_by_rule_four() {
    let attest = read("kernel_core/process_spawn/capsule_spawn/attested_parent.rs");
    assert!(attest
        .contains("let queued = crate::syscall::microkernel::ipc::serving_call_of(caller, raw);"));
    assert!(attest.contains("super::parent_bind::binds(raw, queued).then_some(Self(raw, None))"));
    let bind = read("kernel_core/process_spawn/capsule_spawn/parent_bind.rs");
    assert!(bind.contains("torn_down: p.teardown_claimed.load(Ordering::Acquire),"));
    assert!(bind.contains("started_ms: p.start_time_ms.load(Ordering::Acquire),"));
    assert!(bind.contains("super::parent_rule::binds(named, queued)\n}"));
    let push = read("syscall/microkernel/ipc/pending_reply/push.rs");
    // The call's time is read before PENDING is taken, and stamped under it.
    let now = push.find("let now = crate::time::timestamp_millis();").expect("now");
    let lock = push.find("let mut map = PENDING.lock();").expect("lock");
    assert!(now < lock && push.contains("entry.queued_ms = now;"));
}

#[test]
fn a_child_is_added_under_its_parent_only_while_that_parent_is_live() {
    let create = read("process/core/table/create.rs");
    assert!(create.contains("super::enter::enter(pcb, parent_override.map(|_| parent_pid))?;"));
    assert_eq!(create.matches("PROCESS_TABLE.add(pcb)").count(), 1, "the off route alone");
    let access = read("process/core/table/access.rs");
    let add = &access[access.find("pub(crate) fn add_under(").expect("add_under")..];
    let write = add.find("let mut table = self.inner.write();").expect("one hold");
    let check = add.find("if parent.is_some_and(|want| !table.iter()").expect("the parent read");
    assert!(write < check && check < add.find("table.push(pcb);").expect("the add"));
    assert!(add.contains("!matches!(*p.state.lock(), Zombie(_) | Terminated(_))"));
}

/// Condition 12 and R5: a hold of the quarantine on the run, set between
/// the measure and the start, ends the child before its first instruction.
#[test]
fn a_held_run_ends_the_child_before_it_first_runs() {
    let install = read("kernel_core/process_spawn/capsule_spawn/runner/install/install.rs");
    let at = |s: &str| install.find(s).unwrap_or_else(|| panic!("no {s}"));
    let loaded = at("super::staged_run::loaded(params, image)?;");
    assert!(at("let entry = load_elf_into_pid(") < loaded);
    assert!(loaded < at("crate::sched::add_to_run_queue(pid);"));
    let staged = read("kernel_core/process_spawn/capsule_spawn/runner/install/staged_run.rs");
    assert!(staged.contains("quarantine::held_top(run.start, run.len).is_none()"));
    assert!(staged.contains("[STAGE-INTEGRITY] run held before start pages={pages} measurement="));
    assert!(staged.contains("Err(SpawnError::ElfLoad)"));
}

/// Minor 4 of the hostile review: the C2 refusal, a parent that ended before
/// its child entered the table, is its own error, EPERM on `MkCapsuleLoad`.
#[test]
fn a_parent_ended_before_the_child_entered_is_eperm() {
    let enter = read("process/core/table/enter.rs");
    assert!(enter.contains("PROCESS_TABLE.add_under(pcb, parent).map_err(|pcb| {"));
    assert!(enter.contains("        Refused::ParentEnded\n    })"));
    let live = read("kernel_core/process_spawn/capsule_spawn/runner/install/parent_live.rs");
    assert!(live.contains("Refused::ParentEnded => SpawnError::ParentEnded,"));
    let install = read("kernel_core/process_spawn/capsule_spawn/runner/install/install.rs");
    assert!(install.contains("return Err(super::parent_live::refused(why));"));
    let map = read("syscall/microkernel/capsule_load/errno.rs");
    let arm = "LoadError::Spawn(SpawnError::ParentEnded) => ERRNO_PERM,";
    assert!(map.find(arm).expect(arm) < map.find("LoadError::Spawn(_)").expect("the rest"));
}
