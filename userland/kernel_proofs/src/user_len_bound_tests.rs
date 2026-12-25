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

//! Every copy of a length a program names out of its memory into the kernel
//! is held to a bound before it is made: a copy into a slice of a fixed
//! buffer to the size of that buffer, and a copy into the heap
//! (read_user_bytes, itself capped at 16 MiB and taken fallibly) to the
//! bound of what the call carries. Read from src as it ships: each site is
//! listed with the guard it passes first and, where the buffer is fixed,
//! the buffer the guard is the size of. A new site fails here until it is
//! listed.

use std::path::{Path, PathBuf};

/// (file, guard, copy, buffer): the guard comes before the copy in the
/// file; the buffer, when not empty, is declared in the function of the copy.
const SITES: &[(&str, &str, &str, &str)] = &[
    (
        "src/syscall/dispatch/crypto/hash/handler.rs",
        "len == 0 || len > 1024 * 1024",
        "read_user_bytes(data, len as usize)",
        "",
    ),
    (
        "src/syscall/dispatch/crypto/keccak/handler.rs",
        "len == 0 || len > 1024 * 1024",
        "read_user_bytes(data, len as usize)",
        "",
    ),
    (
        "src/syscall/microkernel/device_proof/enroll/call.rs",
        "if in_len > INPUT_MAX as u64 {",
        "read_user_bytes(in_ptr, n as usize)",
        "",
    ),
    (
        "src/syscall/microkernel/tool_run.rs",
        "nlen == 0 || nlen > MAX_NAME",
        "read_user_bytes(name_ptr, nlen)",
        "",
    ),
    (
        "src/syscall/microkernel/tool_run.rs",
        "if alen > MAX_ARGV {",
        "read_user_bytes(argv_ptr, alen)",
        "",
    ),
    (
        "src/syscall/microkernel/tool_run.rs",
        "if len > ENV_BYTES_MAX {",
        "read_user_bytes(env_ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/capsule_load/staged/records.rs",
        "admitted(Artifact::Args, req.args_len)",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/capsule_load/copy.rs",
        "if !admitted(kind, len) {",
        "read_user_bytes(from, k)",
        "",
    ),
    (
        "src/syscall/microkernel/proc_stdin.rs",
        "if buf_len > crate::ipc::nonos_channel::MAX_MESSAGE_SIZE {",
        "read_user_bytes(buf_ptr, buf_len)",
        "",
    ),
    (
        "src/syscall/microkernel/app_install.rs",
        "if len > MAX_ID ||",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/app_launch_take.rs",
        "if free || len > MOST ||",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/family_fact/mod.rs",
        "FACT_HOLDS => {",
        "read_user_bytes(ptr, 32)",
        "",
    ),
    (
        "src/syscall/microkernel/acpi/reserved.rs",
        ".filter(|l| *l <= most)",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/acpi/usb_ports.rs",
        ".filter(|l| *l <= MAX_PORTS * PORT_LEN)",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/acpi/cpu.rs",
        ".filter(|l| *l <= MAX_RECORD)",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/acpi/loaded.rs",
        ".filter(|l| (1..=MAX_LOADED).contains(l))",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/acpi/platform.rs",
        ".filter(|l| *l <= MAX_RECORD)",
        "read_user_bytes(ptr, len)",
        "",
    ),
    (
        "src/syscall/microkernel/spawn_instance.rs",
        "if n == 0 || n > MAX_NAME {",
        "read_user_bytes(name_ptr, n)",
        "",
    ),
    (
        "src/process/foreign/spawn.rs",
        "if name_len == 0 || name_len as usize > MAX_NAME {",
        "read_user_bytes(name_ptr, name_len as usize)",
        "",
    ),
    (
        "src/syscall/microkernel/process/thread_name.rs",
        "n.min(NAME_READ)",
        "&mut name[..take]",
        "[0u8; NAME_READ]",
    ),
    (
        "src/syscall/microkernel/app_install_detail.rs",
        "buf_len > MAX as u64",
        "&mut line[..n]",
        "[0u8; MAX]",
    ),
    (
        "src/syscall/microkernel/capability/message.rs",
        "let n = msg_len(len)?;",
        "&mut bytes[..n]",
        "[0u8; MSG_BYTES]",
    ),
    (
        "src/syscall/microkernel/hv_vmbus/messages.rs",
        "Ok(n) if n <= PAYLOAD_MAX => n,",
        "&mut payload[..len]",
        "[0u8; PAYLOAD_MAX]",
    ),
    (
        "src/syscall/microkernel/stdout_write.rs",
        "if len > MAX_LEN {",
        "&mut buf[..len]",
        "[0u8; MAX_LEN]",
    ),
    (
        "src/syscall/microkernel/data/passphrase.rs",
        "(min..=PASSPHRASE_MAX).contains(&len)",
        "&mut buf[..len]",
        "[0u8; PASSPHRASE_MAX]",
    ),
    (
        "src/syscall/microkernel/data/name.rs",
        "(2..=NAME_MAX).contains(&len)",
        "&mut out[..len]",
        "[0u8; NAME_MAX]",
    ),
    (
        "src/syscall/microkernel/store_write.rs",
        "if len > MAX_LEN ||",
        "&mut buf[..len]",
        "[0u8; MAX_LEN]",
    ),
    (
        "src/syscall/microkernel/workbench_of.rs",
        "host_len > MAX_HOST as u64",
        "&mut raw[..len]",
        "[0u8; MAX_HOST]",
    ),
    ("src/syscall/microkernel/debug.rs", "if len > MAX_LEN {", "&mut buf[..len]", "[0u8; MAX_LEN]"),
    (
        "src/syscall/microkernel/drive_proof.rs",
        ".min(PIECE_BYTES as u64)",
        "&mut piece[..want]",
        "",
    ),
    (
        "src/syscall/microkernel/workbench_consent/host.rs",
        "len > MAX_HOST as u64",
        "&mut raw[..len]",
        "[0u8; MAX_HOST]",
    ),
    (
        "src/syscall/microkernel/workbench_consent/publish.rs",
        "name_len > MAX_APP as u64",
        "&mut typed[..len]",
        "[0u8; MAX_APP]",
    ),
    (
        "src/syscall/dispatch/router/graphics_present/blit.rs",
        "core::cmp::min(bounce.0.len(), row_bytes - copied)",
        "&mut bounce.0[..chunk]",
        "",
    ),
    ("src/memory/api.rs", "buf.len().min(", "&mut buf[..copy_len]", ""),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// A line that copies a length out of user memory: into the heap, or into
/// a slice of a buffer.
fn is_site(line: &str) -> bool {
    let code = line.trim_start();
    if code.starts_with("//") || code.starts_with("use ") || code.starts_with("pub use ") {
        return false;
    }
    code.contains("read_user_bytes(")
        || (code.contains("copy_from_user(") && code.contains("&mut ") && code.contains("[.."))
}

fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
            continue;
        }
        let rel = p.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/");
        if !rel.ends_with(".rs") || rel.starts_with("src/usercopy/") || rel.ends_with("_tests.rs") {
            continue;
        }
        for line in std::fs::read_to_string(&p).unwrap().lines().filter(|l| is_site(l)) {
            out.push((rel.clone(), line.trim().to_string()));
        }
    }
}

#[test]
fn each_listed_copy_passes_its_bound_first() {
    for &(file, guard, copy, buffer) in SITES {
        let src = read(file);
        let at = src.find(copy).unwrap_or_else(|| panic!("{file}: no copy `{copy}`"));
        src[..at]
            .rfind(guard)
            .unwrap_or_else(|| panic!("{file}: `{copy}` before its bound `{guard}`"));
        if !buffer.is_empty() {
            let func = src[..at].rfind("fn ").expect("a function");
            assert!(
                src[func..at].contains(buffer),
                "{file}: the buffer of `{copy}` is not `{buffer}`"
            );
        }
    }
}

#[test]
fn every_copy_of_a_named_length_is_listed() {
    let mut found = Vec::new();
    walk(&root().join("src"), &mut found);
    for (file, line) in &found {
        let listed = SITES.iter().any(|&(f, _, copy, _)| f == file && line.contains(copy));
        assert!(listed, "{file}: `{line}` copies a named length with no bound listed here");
    }
    assert_eq!(found.len(), SITES.len(), "a listed site is gone or doubled: {found:?}");
}

#[test]
fn the_heap_copy_is_capped_and_fallible() {
    let bytes = read("src/usercopy/bytes.rs");
    assert!(bytes.contains("const MAX_USER_COPY_SIZE: usize = 16 * 1024 * 1024;"));
    let body = &bytes[bytes.find("pub fn read_user_bytes").unwrap()..];
    let cap = body.find("if len > MAX_USER_COPY_SIZE {").expect("the cap");
    assert!(cap < body.find("take_buffer(len)?").expect("a fallible take"), "taken before the cap");
}
