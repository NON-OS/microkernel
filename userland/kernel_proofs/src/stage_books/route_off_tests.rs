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

//! Minor 1 of the re-review: with `nonos-staged-load` off the kernel takes
//! the route of main. Every stricter rule the staged load brought (the bind
//! of the parent, the C2 refusal, the account of each block, the low water)
//! is behind the feature, and the arm without it is the code of main; the
//! installer reads a launcher image at most `ELF_MAX`, the cap of main, as
//! no kernel feature reaches a capsule build.

const ON: &str = "#[cfg(feature = \"nonos-staged-load\")]";
const OFF: &str = "#[cfg(not(feature = \"nonos-staged-load\"))]";

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|_| panic!("{path}"))
}

/// The text after the attribute `cfg` placed just before `item`, which
/// must be found once.
fn arm<'a>(src: &'a str, cfg: &str, item: &str) -> &'a str {
    let at = src.find(item).unwrap_or_else(|| panic!("no {item}"));
    assert_eq!(src.matches(item).count(), 1, "{item} more than once");
    assert!(src[..at].trim_end().ends_with(cfg), "{item} not under {cfg}");
    &src[at..]
}

#[test]
fn without_the_feature_the_parent_binds_as_on_main() {
    let bind = read("../../src/kernel_core/process_spawn/capsule_spawn/parent_bind.rs");
    arm(&bind, ON, "pub(super) fn binds(raw: u32, queued: Option<u64>) -> bool {\n    let named");
    let off =
        arm(&bind, OFF, "pub(super) fn binds(raw: u32, queued: Option<u64>) -> bool {\n    crate");
    assert!(off.contains("crate::process::get_process(raw).is_some() && queued.is_some()\n}"));
    let root = read("../../src/kernel_core/process_spawn/capsule_spawn/mod.rs");
    arm(&root, ON, "mod parent_rule;");
    let served = read("../../src/syscall/microkernel/ipc/pending_reply/served.rs");
    arm(&served, ON, "fn owed(e: &Entry) -> bool {\n    eligible(e) && !e.given_up\n}");
    arm(&served, OFF, "fn owed(_: &Entry) -> bool {\n    true\n}");
}

#[test]
fn without_the_feature_a_child_enters_the_table_as_on_main() {
    let enter = read("../../src/process/core/table/enter.rs");
    arm(&enter, ON, "pub(super) fn enter(pcb: Arc<ProcessControlBlock>, parent:");
    arm(&enter, ON, "ParentEnded,\n");
    let create = read("../../src/process/core/table/create.rs");
    arm(&create, ON, "    super::enter::enter(pcb, parent_override.map(|_| parent_pid))?;");
    let off = arm(&create, OFF, "    PROCESS_TABLE.add(pcb);\n");
    assert!(off
        .starts_with("    PROCESS_TABLE.add(pcb);\n    crate::capabilities::held::open_process("));
    arm(&read("../../src/process/core/table/access.rs"), ON, "pub(crate) fn add_under(");
    let error = read("../../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs");
    arm(&error, ON, "ParentEnded,");
    let errno = read("../../src/syscall/microkernel/capsule_load/errno.rs");
    arm(&errno, ON, "LoadError::Spawn(SpawnError::ParentEnded) => ERRNO_PERM,");
    let live =
        read("../../src/kernel_core/process_spawn/capsule_spawn/runner/install/parent_live.rs");
    arm(&live, ON, "Refused::ParentEnded => SpawnError::ParentEnded,");
}

#[test]
fn without_the_feature_no_block_holds_an_account_and_no_hold_moves_the_low_water() {
    arm(&read("../../src/process/core/pcb.rs"), ON, "pub stage_account: Arc<");
    arm(
        &read("../../src/process/core/table/build_pcb.rs"),
        ON,
        "stage_account: standing.account()?,",
    );
    let standing = read("../../src/process/core/table/standing.rs");
    arm(&standing, ON, "stage: Option<Arc<StageAccount>>,");
    arm(&standing, ON, "stage: None,");
    arm(&standing, ON, "pub(super) fn account(&self)");
    let off = arm(&standing, OFF, "pub(super) fn thread(caps: u64, workbench: Option<u64>, _:");
    assert!(off.contains("{\n        Standing { caps, workbench }\n    }"));
    let api = read("../../src/memory/phys/allocator/api.rs");
    arm(&api, ON, "fn lower(state: &AllocatorState, low: &mut usize) {");
    arm(&api, OFF, "fn lower(_: &AllocatorState, _: &mut usize) {}");
}

#[test]
fn the_installer_reads_as_main_but_under_its_own_feature_in_the_stage_lane() {
    let dir = "../../userland/capsule_installer/src/server/handlers/";
    let root = read(&format!("{dir}load_by_name.rs"));
    arm(&root, ON, "mod artifacts;\n#[cfg(not");
    arm(&root, OFF, "#[path = \"load_by_name/artifacts_unstaged.rs\"]");
    arm(&root, ON, "mod mapped;");
    let main = read(&format!("{dir}load_by_name/artifacts_unstaged.rs"));
    assert!(
        main.contains("Self::read_within(pid, name, [MAX_ARTIFACT; 4])")
            && !main.contains("Mapped")
    );
    let staged = read(&format!("{dir}load_by_name/artifacts.rs"));
    assert!(staged.contains("Mapped::read(pid, &path(name, EXTS[0]), MAX_ARTIFACT)"));
    assert!(staged.contains("pub(super) const MAX_ARTIFACT: u32 = 16 * 1024 * 1024;"));
    assert_eq!(super::bounds::ELF_MAX, 16 * 1024 * 1024, "the cap of main");
    let open = read(&format!("{dir}load_by_name/open.rs"));
    let off = arm(&open, OFF, "fn lengths(pid: u32, name: &[u8]) -> Result<[u32; 4], i32> {\n    let mut lens = [0u32; 4];\n    for (len");
    assert!(off.contains("filter(|&l| l <= OPEN_BYTES_MAX).ok_or(EPERM)?;"));
    arm(&open, ON, "use super::artifacts::RECORDS;");
    let cargo = read("../../userland/capsule_installer/Cargo.toml");
    assert!(cargo.contains("[features]\n") && cargo.contains("\nnonos-staged-load = []\n"));
    let stage = read("../../mk/43-store-stage.mk");
    let lane = &stage[stage.find("ifneq ($(NONOS_STAGE_TESTS),)").expect("the lane")..];
    assert!(lane.contains(
        "installer_CARGO_FEATURES := $(strip $(installer_CARGO_FEATURES) nonos-staged-load)"
    ));
    assert!(!read("../../userland/capsule_installer/Capsule.mk").contains("nonos-staged-load"));
}
