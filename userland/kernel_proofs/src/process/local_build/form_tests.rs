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

//! A local-form spawn is proved by this machine enrolled local-build root
//! alone, chosen by an empty certificate, and its label is the service of nobody.

use super::{at, body};

const LOADER: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs"
);
const PROOF: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs"
);
const SPAWN_CALL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/call.rs");
const LOCAL_CALL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/local.rs");
const RESERVED: &str = include_str!("../../../../../src/services/registry/reserved.rs");

#[test]
fn only_this_machines_enrolled_local_root_proves_a_local_spawn() {
    let proved = body(PROOF, "pub(super) fn proved(");
    let developer = body(PROOF, "pub(super) fn developer(");
    assert!(proved.contains("let (root, authority) = developer().map_err(|_| denied(NO_ROOT))?;"));
    let denied = body(PROOF, "fn denied(");
    assert!(
        denied.trim_end().ends_with("LoadError::NotLocalBuild"),
        "a logged refusal is still one"
    );
    assert!(developer.contains("crate::security::local_build::root()"));
    assert!(
        developer.contains("Some(a @ Authority::Developer(_)) => Ok((root, a)),")
            && developer.contains("_ => Err(LoadError::NotLocalBuild),"),
        "a root not enrolled this session, or the vendor's, proves nothing"
    );
    assert!(
        proved.contains("local_build::verify(trailer, &digest, requested_caps, &root)"),
        "the tag is checked over exactly this image and these caps"
    );
    let spawn = body(LOADER, "pub(crate) fn spawn_local_child(");
    let proof = at(spawn, "proved(elf, trailer, requested_caps)?");
    assert!(proof < at(spawn, "rules::local_admit(true,"));
    assert!(at(spawn, "rules::local_admit(true,") < at(spawn, "start(parent, Admitted {"));
    // The start the local and release forms share.
    let start = body(LOADER, "pub(super) fn start(");
    let start_at = body(LOADER, "pub(super) fn start_at(");
    assert!(start_at.contains("root: Some(root),"), "a local build is always held to a root");
    assert!(start.contains("start_at(parent, a, elf, root, args, stdio)"));
    assert!(
        start.contains("crate::process::file_root(parent.pid()).ok_or(LoadError::BeyondParent)?"),
        "a parent with no live record is refused, never read as the whole store"
    );
    assert!(start.contains("rules::narrow_root(parent_root.as_deref(), asked_root, trees)"));
    assert!(start.contains("let trees = crate::security::local_build::tool_trees::trees();"));
}

#[test]
fn the_local_form_is_chosen_by_an_empty_certificate_and_names_a_root() {
    let run = body(SPAWN_CALL, "fn run(");
    assert!(at(run, "if req.cert_len == 0 {") < at(run, "let artifacts = CapsuleArtifacts"));
    assert!(body(LOCAL_CALL, "pub(super) fn local(").contains("spawn_local_child)"));
    let local = body(LOCAL_CALL, "fn cert_less(");
    assert!(local.contains("req.manifest_len == 0 || req.manifest_len > ROOT_MAX"));
    // One bound for every form that names a root: form.rs holds it.
    assert!(LOCAL_CALL.contains("use super::form::ROOT_MAX;"));
    assert!(!LOCAL_CALL.contains("4096") && !LOCAL_CALL.contains("const "));
    assert!(local.contains("core::str::from_utf8(&root)"));
}

#[test]
fn no_service_is_ever_registered_under_a_local_builds_label() {
    let f = body(RESERVED, "pub(crate) fn is_reserved_service(");
    assert!(f.contains("name == \"local\"") && f.contains("name.starts_with(\"local.\")"));
}
