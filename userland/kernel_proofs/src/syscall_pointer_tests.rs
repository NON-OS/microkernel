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

//! Every pointer a system call takes from a program reaches the user copy
//! layer (src/usercopy), which holds it to the user half, to pages mapped
//! and readable or writable to the program, and, for a typed value, to its
//! alignment; usercopy_proofs holds that layer itself. Read from
//! src/syscall as it ships: each `sys_` or `handle_` function with an
//! argument named as a pointer either calls the layer itself, hands the
//! pointer to a helper whose file does (HANDOFF), or takes no user memory
//! by it (NOT_USER, each with why). A new call with a pointer fails here
//! until it is one of the three.

use std::path::{Path, PathBuf};

/// A call of the layer: a check of a range, or a copy that makes one.
const LAYER: &[&str] = &[
    "validate_user_read",
    "validate_user_write",
    "copy_from_user",
    "copy_to_user",
    "read_user_bytes",
    "read_user_value",
    "write_user_bytes",
    "write_user_value",
    "with_user_bytes",
];

/// The call, and the file under src/syscall its pointer is copied in.
const HANDOFF: &[(&str, &str)] = &[
    ("handle_hmac_sha256", "dispatch/crypto/primitives/copy.rs"),
    ("handle_machine_key", "dispatch/crypto/primitives/copy.rs"),
    ("handle_hkdf_sha256", "dispatch/crypto/primitives/copy.rs"),
    ("handle_x25519_public", "dispatch/crypto/primitives/copy.rs"),
    ("handle_x25519_shared", "dispatch/crypto/primitives/copy.rs"),
    ("handle_crypto_encrypt", "dispatch/crypto/aead/copy.rs"),
    ("handle_crypto_decrypt", "dispatch/crypto/aead/copy.rs"),
    ("handle_crypto_encrypt_aad", "dispatch/crypto/aead/copy.rs"),
    ("handle_crypto_decrypt_aad", "dispatch/crypto/aead/copy.rs"),
    ("sys_local_verify", "microkernel/local_image.rs"),
    ("sys_ipc_reply", "microkernel/ipc/payload_in.rs"),
    ("sys_ipc_reply_to", "microkernel/ipc/payload_in.rs"),
    ("sys_ipc_send_to_pid", "microkernel/ipc/payload_in.rs"),
    ("handle_crypto_random", "dispatch/crypto/random.rs"),
    ("sys_app_install", "microkernel/app_install.rs"),
    ("sys_app_install_status", "microkernel/app_install_detail.rs"),
    ("sys_app_launch", "microkernel/app_launch_take.rs"),
    ("sys_app_uninstall", "microkernel/app_install.rs"),
    ("sys_ep_receive", "microkernel/capability/message.rs"),
    ("sys_ep_reply_receive", "microkernel/capability/message.rs"),
    ("sys_ntf_wait", "microkernel/capability/message.rs"),
    ("sys_capsule_load", "microkernel/capsule_load/handle.rs"),
    ("sys_capsule_verify", "microkernel/capsule_verify/handle.rs"),
    ("sys_data_remove", "microkernel/data/name.rs"),
    ("sys_data_stat", "microkernel/data/name.rs"),
    ("sys_ipc_send", "microkernel/ipc/payload_in.rs"),
    ("sys_proc_output", "microkernel/proc_output.rs"),
    ("sys_proc_error", "microkernel/proc_output.rs"),
    ("sys_proc_spawn", "microkernel/proc_spawn/call.rs"),
    ("sys_private_write", "microkernel/private_write.rs"),
    ("sys_thread_name", "microkernel/process/thread_name.rs"),
    ("sys_send_consent_ask", "microkernel/send_consent.rs"),
    ("sys_send_consent_redeem", "microkernel/send_consent.rs"),
    ("sys_send_consent_take", "microkernel/send_consent.rs"),
    ("sys_tpm_owner", "microkernel/tpm_owner.rs"),
];

/// Calls whose pointer-named argument is no user memory the kernel reads or
/// writes, and why.
const NOT_USER: &[(&str, &str)] = &[
    ("sys_obj_new", "`dst` is a slot of the caller's capability table"),
    ("sys_obj_copy", "`src` and `dst` are slots of the caller's capability table"),
    ("sys_obj_mint", "`src` and `dst` are slots of the caller's capability table"),
    ("sys_obj_move", "`src` and `dst` are slots of the caller's capability table"),
    ("sys_futex_wake", "`vaddr` only names a queue; no byte is read there"),
    ("sys_mmap", "`addr` is where to map in the caller's own space, held by the memory code"),
    ("sys_mprotect", "`addr` is a range of the caller's own space, held by the memory code"),
    ("sys_munmap", "`addr` is a range of the caller's own space, held by the memory code"),
    ("sys_pio_grant", "`_out` is never used: the call is not served here"),
    ("sys_pio_read", "`_out` is never used: the call is not served here"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/syscall")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a source dir") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

fn uses_layer(text: &str) -> bool {
    LAYER.iter().any(|c| text.contains(c))
}

/// Whether `name` reads as a pointer to memory: a `_ptr`, a buffer, an
/// address or an output, by its name.
fn pointer_named(name: &str) -> bool {
    let n = name.trim_start_matches('_');
    n.ends_with("ptr")
        || n.ends_with("buf")
        || n.ends_with("addr")
        || n.ends_with("_va")
        || n == "out"
        || n == "dst"
        || n == "src"
        || n.starts_with("buf")
        || n.starts_with("user")
}

/// Every public call of src/syscall: its name, its pointer-named arguments
/// and its body.
fn calls() -> Vec<(String, Vec<String>, String)> {
    let mut files = Vec::new();
    walk(&root(), &mut files);
    let mut out = Vec::new();
    for f in files {
        let src = std::fs::read_to_string(&f).expect("a source file");
        let mut at = 0;
        while let Some(i) = src[at..].find("fn ") {
            let start = at + i;
            at = start + 3;
            let before = &src[src[..start].rfind('\n').map_or(0, |n| n + 1)..start];
            if !before.trim_start().starts_with("pub") {
                continue;
            }
            let name: String =
                src[at..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if !(name.starts_with("sys_") || name.starts_with("handle_")) {
                continue;
            }
            let Some(open) = src[at..].find('(').map(|o| at + o) else { continue };
            let Some(close) = src[open..].find(')').map(|c| open + c) else { continue };
            let ptrs: Vec<String> = src[open + 1..close]
                .split(',')
                .filter_map(|a| a.split_once(':').map(|(n, _)| n.trim().to_string()))
                .filter(|n| pointer_named(n))
                .collect();
            let Some(body_open) = src[close..].find('{').map(|b| close + b) else { continue };
            let mut depth = 0usize;
            let mut end = body_open;
            for (j, c) in src[body_open..].char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            end = body_open + j;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            out.push((name, ptrs, src[body_open..end].to_string()));
        }
    }
    out
}

#[test]
fn every_pointer_a_system_call_takes_reaches_the_user_copy_layer() {
    let mut unaccounted = Vec::new();
    for (name, ptrs, body) in calls() {
        if ptrs.is_empty() || uses_layer(&body) {
            continue;
        }
        if let Some((_, file)) = HANDOFF.iter().find(|(n, _)| *n == name) {
            let helper = std::fs::read_to_string(root().join(file)).expect("a helper file");
            assert!(uses_layer(&helper), "{name}: {file} calls no part of the user copy layer");
            continue;
        }
        if NOT_USER.iter().any(|(n, _)| *n == name) {
            continue;
        }
        unaccounted.push(format!("{name}({})", ptrs.join(", ")));
    }
    assert!(unaccounted.is_empty(), "pointers that reach no user copy: {unaccounted:?}");
}

#[test]
fn the_lists_name_only_calls_that_are_there() {
    let names: Vec<String> = calls().into_iter().map(|(n, _, _)| n).collect();
    for (n, _) in HANDOFF.iter().chain(NOT_USER) {
        assert!(names.iter().any(|m| m == n), "{n} is listed but is no call of src/syscall");
    }
}

#[test]
fn a_typed_value_is_held_to_its_alignment_by_the_layer() {
    let value = std::fs::read_to_string(root().join("../usercopy/value.rs")).expect("value.rs");
    for f in ["pub fn read_user_value<T: Plain>(", "pub fn write_user_value<T: Plain>("] {
        let at = value.find(f).unwrap_or_else(|| panic!("missing {f}"));
        let body = &value[at..at + value[at..].find("\n}\n").expect("its end")];
        let check = body.find("if misaligned::<T>(user_ptr) {").expect("the alignment held");
        let copy = body.find("copy_").expect("the copy");
        assert!(check < copy, "{f}: copied before its alignment is held");
    }
    assert!(value.contains("align > 1 && !(user_ptr as usize).is_multiple_of(align)"));
}
