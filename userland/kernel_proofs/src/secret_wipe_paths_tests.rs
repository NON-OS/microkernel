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

//! The system calls that hold a passphrase, a key the TPM derives, the
//! device secret or the bytes of a stdin or output pipe in a buffer of
//! their own wipe it on every way out, read from src/syscall as it ships:
//! from where the secret is in the buffer to where it is wiped there is no
//! return and no `?`, so an error after the copy wipes it as success does.
//! A secret a call holds on the heap alone is wiped as its block is freed
//! (kernel_heap_wipe_tests.rs).

use std::path::Path;

/// The file under src/syscall, where the secret is held from, and each
/// wipe it must reach.
const SITES: &[(&str, &str, &[&str])] = &[
    (
        "microkernel/data/passphrase.rs",
        "let mut buf = [0u8; PASSPHRASE_MAX];",
        &["secure_zero(&mut buf);"],
    ),
    ("dispatch/crypto/machine_key.rs", "Ok(mut key) => {", &["secure_zero_slice(&mut key);"]),
    (
        "microkernel/device_proof/device_secret.rs",
        "let mut bytes = [0u8; SECRET_LEN];",
        &["secure_zero_slice(&mut bytes);", "core::mem::size_of_val(&words)) };"],
    ),
    (
        "microkernel/proc_stdin.rs",
        "let name = alloc::format!(\"stdin.{}\", target);",
        &["crate::crypto::secure_zero(&mut data);"],
    ),
    (
        "microkernel/proc_stdin/read.rs",
        "let copied = crate::usercopy::copy_to_user(buf_ptr, &bytes);",
        &["crate::crypto::secure_zero(&mut bytes);"],
    ),
    (
        "microkernel/proc_output.rs",
        "let copied = crate::usercopy::copy_to_user(buf_ptr, &bytes);",
        &["crate::crypto::secure_zero(&mut bytes);"],
    ),
];

fn read(rel: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src").join(rel);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        .lines()
        .map(|l| l.split_once("//").map_or(l, |(c, _)| c))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The code from `from` to the end of the last of `wipes`, or why not.
fn held<'a>(src: &'a str, from: &str, wipes: &[&str]) -> Result<&'a str, String> {
    let start = src.find(from).ok_or(format!("no `{from}`"))?;
    let mut end = start;
    for w in wipes {
        let at = src[start..].find(w).ok_or(format!("no `{w}` after `{from}`"))? + start;
        end = end.max(at + w.len());
    }
    Ok(&src[start..end])
}

/// Each way out of `held` that would skip the wipe.
fn exits(held: &str) -> Vec<&'static str> {
    ["return", "?;", "?)", "?.", "panic!", "unwrap()", "expect("]
        .into_iter()
        .filter(|e| held.contains(e))
        .collect()
}

#[test]
fn each_secret_is_wiped_on_every_way_out_of_its_call() {
    for (file, from, wipes) in SITES {
        let src = read(&format!("syscall/{file}"));
        let span = held(&src, from, wipes).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert_eq!(
            exits(span),
            Vec::<&str>::new(),
            "{file}: a way out between `{from}` and its wipe"
        );
    }
}

#[test]
fn a_pipe_message_refused_is_wiped_and_a_message_wipes_itself() {
    let stdin = read("syscall/microkernel/proc_stdin.rs");
    let refused = stdin.find("StrictEnqueueError::QueueFull(mut refused)").expect("the refusal");
    assert!(stdin[refused..].contains("crate::crypto::secure_zero(&mut refused.data);"));
    let wipe = read("ipc/nonos_channel/wipe.rs");
    let drop = wipe.find("impl Drop for IpcMessage").expect("a message wipes itself");
    assert!(wipe[drop..].contains("wipe(&mut self.data);"));
}

#[test]
fn the_reader_finds_a_way_out_before_the_wipe() {
    let src = "let mut buf = [0u8; 4];\nif bad { return -1; }\nsecure_zero(&mut buf);";
    let span = held(src, "let mut buf", &["secure_zero(&mut buf);"]).expect("a span");
    assert_eq!(exits(span), ["return"]);
    let src = "let mut buf = [0u8; 4];\nlet x = f(&buf)?;\nsecure_zero(&mut buf);";
    assert_eq!(
        exits(held(src, "let mut buf", &["secure_zero(&mut buf);"]).expect("a span")),
        ["?;"]
    );
    assert!(held(
        "secure_zero(&mut buf);\nlet mut buf = [0u8; 4];",
        "let mut buf",
        &["secure_zero"]
    )
    .is_err());
}
