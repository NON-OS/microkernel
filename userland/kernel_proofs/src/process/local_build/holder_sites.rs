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

//! The files and lines the source pin of the holder token holds to
//! (holder_pin.rs), each a site the hold pin page of the ADR 0006 plan names.

const INSTANCE: &str = "kernel_core/process_spawn/capsule_spawn/instance/spawn.rs";
const FINISH: &str = "kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs";
const HOLD: &str = "process/core/pcb_hold.rs";
const CAPS: &str = "kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs";
const INSTALL: &str = "userspace/capsule_linux/install.rs";
const ROLE: &str = "userspace/capsule_linux/role_spawn.rs";
const PROOF: &str = "userspace/capsule_spawn_proof/spawn.rs";
const TERMINAL: &str = "userspace/capsule_terminal/spawn.rs";

/// Each file that may name `LocalSignHolder`, and the times it names
/// `linux_install`, `terminal` and `spawn_proof` outside a comment line.
pub(super) const ALLOWED: [(&str, [usize; 3]); 10] = [
    (INSTANCE, [0, 0, 0]),
    (CAPS, [0, 0, 0]),
    ("kernel_core/process_spawn/capsule_spawn/runner/start.rs", [0, 0, 0]),
    (HOLD, [0, 0, 0]),
    ("security/local_build/holder_kind.rs", [0, 0, 0]),
    (INSTALL, [1, 0, 0]),
    (ROLE, [0, 0, 0]),
    (PROOF, [0, 0, 3]),
    (TERMINAL, [0, 4, 0]),
    ("userspace/sign_holder.rs", [1, 1, 1]),
];

/// Every line of src/ that hands a holder on, or a kind of one, by file.
pub(super) const SITES: [(&str, &str); 32] = [
    ("kernel_core/process_spawn/capsule_spawn/instance/mod.rs", "pub(crate) use spawn::spawn_next_held;"),
    (INSTANCE, "Start { tool: None, holder, toolchains: None },"),
    (INSTANCE, "holder: Option<LocalSignHolder>,"),
    (INSTANCE, "pub(crate) fn spawn_next_held("),
    (INSTANCE, "spawn_next_held(app, None)"),
    ("kernel_core/process_spawn/capsule_spawn/mod.rs", "pub(crate) use instance::spawn_next_held;"),
    (FINISH, "if let Some(holder) = &start.holder {"),
    (FINISH, "p.hold.record_holder(holder);"),
    (CAPS, "let kind = mask.holder.map(|h| h.kind());"),
    ("kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs", "holder: None,"),
    ("kernel_core/process_spawn/capsule_spawn/runner/install/params.rs", "holder: self.start.holder.as_ref(),"),
    ("kernel_core/process_spawn/capsule_spawn/runner/verified.rs", "Start { tool: None, holder: None, toolchains: None },"),
    ("kernel_core/process_spawn/capsule_spawn/runner/image_start.rs", "let start = Start { tool: None, holder: None, toolchains: None };"),
    (HOLD, "*self.sign_holder.lock() = Some(HeldSign { kind: holder.kind() });"),
    (HOLD, "pub(crate) fn record_holder(&self, holder: &LocalSignHolder) {"),
    (HOLD, "self.sign_holder.lock().as_ref().map(|h| h.kind)"),
    (HOLD, "sign_holder: Mutex<Option<HeldSign>>,"),
    (HOLD, "struct HeldSign {"),
    (INSTALL, "spawn_role(&INSTALL, Some(argv), Some(LocalSignHolder::linux_install()))"),
    (INSTALL, "spawn_role(role, Some(argv), None)"),
    (INSTALL, "use super::role_spawn::spawn_role;"),
    (ROLE, "holder: Option<LocalSignHolder>,"),
    (ROLE, "let start = Start { tool: None, holder, toolchains: None };"),
    (ROLE, "pub(super) fn spawn_role("),
    ("userspace/capsule_linux/terminal/run.rs", "match spawn_role(&TERMINAL[slot], None, None) {"),
    ("userspace/capsule_linux/terminal/run.rs", "use super::super::role_spawn::spawn_role;"),
    (PROOF, "Start { tool: None, holder: Some(LocalSignHolder::spawn_proof()), toolchains: None };"),
    (TERMINAL, "let start = Start { tool: None, holder: Some(LocalSignHolder::terminal()), toolchains: None };"),
    (TERMINAL, "spawn_next_held(&app, Some(LocalSignHolder::terminal()))"),
    (TERMINAL, "spawn_next_held, spawn_verified_start, CapsuleSpecVerified, InstanceSpawn, SpawnError, Start,"),
    ("userspace/tool_capsules/spec.rs", "let start = Start { tool, holder: None, toolchains: None };"),
    ("fs/vfs_capsule/spawn.rs", "let start = Start { tool: None, holder: None, toolchains: Some(ToolchainReader::vfs()) };"),
];
