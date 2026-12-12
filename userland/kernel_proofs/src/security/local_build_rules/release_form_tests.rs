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

//! The release form of MkProcSpawn pinned in the kernel source: selected by
//! one bit beside the stdio routes, with no certificate, proved before the
//! program is mapped, and refused alike when its trailer folds to no
//! enrolled root and when it does not fold.

const SPAWN: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/mod.rs");
const REQUEST: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/request.rs");
const CHILD: &str = include_str!(
    "../../../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs"
);
const RELEASE: &str = include_str!("../../../../../src/security/dev_roots/release.rs");

#[test]
fn the_release_form_is_one_bit_past_the_routes_and_takes_no_certificate() {
    assert!(REQUEST.contains("pub(super) const RELEASE_FORM: u32 = 1 << 8;"));
    let routes =
        SPAWN.find("from_request(\n        req.reserved & !(RELEASE_FORM | TOOL_FORM),").unwrap();
    let cert =
        SPAWN.find("if release && req.cert_len != 0 {\n        return Err(ERRNO_INVAL);").unwrap();
    let read = SPAWN.find("let args = read_blob(").unwrap();
    assert!(routes < cert && cert < read, "a certificate is read for a release form");
    let form = SPAWN.find("if release {\n            return local::release(&req, &args, stdio);");
    assert!(form.unwrap() < SPAWN.find("return copy(&req, &args, stdio);").unwrap());
}

#[test]
fn the_program_is_proved_before_any_of_it_is_mapped() {
    let fold =
        CHILD.find("let pinned = release_for(&measurement, requested_caps, trailer);").unwrap();
    let admit =
        CHILD.find("rules::release_admit(pinned.map(|(_, c)| c), requested_caps, granted, held)");
    let start = CHILD.find("start(parent, Admitted { measurement, authority, caps }").unwrap();
    assert!(fold < admit.unwrap() && admit.unwrap() < start);
    assert!(!CHILD.contains("spawn_local_install"), "the release form maps on its own path");
    assert!(CHILD.contains("let granted = crate::security::dev_grants::granted(&measurement);"));
}

#[test]
fn a_root_is_found_only_at_the_app_slot_under_the_pinned_epoch() {
    assert!(RELEASE.contains("let ctx = capsule_context(digest, caps, RELEASE_EPOCH);"));
    assert!(RELEASE.contains("(Some(APP_SLOT), root) => root,"));
    assert!(RELEASE.contains("TABLE.lock().pinned(&root).map(|(slot, pin)| (slot, pin.caps))"));
}

#[test]
fn a_release_form_naming_a_certificate_is_einval_with_nothing_read_or_mapped() {
    let run = &SPAWN[SPAWN.find("fn run(req_ptr: u64)").unwrap()..];
    let refuse =
        run.find("if release && req.cert_len != 0 {\n        return Err(ERRNO_INVAL);").unwrap();
    // Before the reservation, every copy and every start: no byte of the
    // program is copied, so none is mapped.
    for later in [
        "let _held = hold(&[",
        "read_blob(Artifact::",
        "spawn_child(artifacts",
        "local::release(&req, &args, stdio)",
        "local(&req, &args, stdio)",
        "copy(&req, &args, stdio)",
    ] {
        assert!(refuse < run.find(later).unwrap(), "{later} comes before the refusal");
    }
}
