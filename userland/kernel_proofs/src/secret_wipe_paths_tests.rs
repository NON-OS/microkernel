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
//! their own, and the data volume's paths that hold the key that wraps its
//! key or the key itself, wipe it on every way out, read from src as it
//! ships:
//! from where the secret is in the buffer to where it is wiped there is no
//! return and no `?`, so an error after the copy wipes it as success does.
//! A secret a call holds on the heap alone is wiped as its block is freed
//! (kernel_heap_wipe_tests.rs).

use std::path::Path;

/// The file under src, where the secret is held from, and each wipe it
/// must reach.
const SITES: &[(&str, &str, &[&str])] = &[
    (
        "syscall/microkernel/data/passphrase.rs",
        "let mut buf = [0u8; PASSPHRASE_MAX];",
        &["secure_zero(&mut buf);"],
    ),
    (
        "syscall/dispatch/crypto/machine_key.rs",
        "Ok(mut key) => {",
        &["secure_zero_slice(&mut key);"],
    ),
    (
        "syscall/microkernel/device_proof/device_secret.rs",
        "let mut bytes = [0u8; SECRET_LEN];",
        &["secure_zero_slice(&mut bytes);", "core::mem::size_of_val(&words)) };"],
    ),
    (
        "syscall/microkernel/proc_stdin.rs",
        "let name = StackName::of(\"stdin.\", u64::from(target));",
        &["crate::crypto::secure_zero(&mut data);"],
    ),
    (
        "syscall/microkernel/proc_stdin/read.rs",
        "let copied = crate::usercopy::copy_to_user(buf_ptr, &bytes);",
        &["crate::crypto::secure_zero(&mut bytes);"],
    ),
    (
        "syscall/microkernel/proc_output.rs",
        "let copied = crate::usercopy::copy_to_user(buf_ptr, &bytes);",
        &["crate::crypto::secure_zero(&mut bytes);"],
    ),
    // The key that wraps the volume key, from the passphrase, and the
    // volume key once it is unsealed or made.
    (
        "fs/blockfs_volume/passphrase_open.rs",
        "let unsealed = unseal_key(&kek, &sealed);",
        &["secure_zero(&mut kek);"],
    ),
    (
        "fs/blockfs_volume/passphrase_open.rs",
        "let opened = mount_or_format(&key, plan, &Keyed::Passphrase(sealed));",
        &["secure_zero(&mut key);"],
    ),
    (
        "fs/blockfs_volume/passphrase_create.rs",
        "let done = seal_key(&kek, &mut sealed, &key);",
        &["secure_zero(&mut kek);"],
    ),
    ("fs/blockfs_volume/passphrase_create.rs", "if !done {", &["secure_zero(&mut key);"]),
    (
        "fs/blockfs_volume/passphrase_create.rs",
        "let opened = mount_or_format(&key, plan, &Keyed::Passphrase(sealed));",
        &["secure_zero(&mut key);"],
    ),
    // The open volume's key, as the volume held in memory is dropped and as
    // the machine goes down.
    (
        "fs/blockfs_volume/keep_switch.rs",
        "if let Some(mut state) = volume.take() {",
        &["crate::crypto::secure_zero(&mut state.key);"],
    ),
    ("fs/blockfs_volume/state.rs", "VOLUME.try_now(|v|", &["secure_zero_slice(&mut s.key)"]),
    // The buffer a sealed or wrapped volume key is opened in, and the keys
    // that wrap it once the open or the wrap is done.
    (
        "fs/blockfs_volume/key_seal.rs",
        "let mut buf = sealed.key_and_tag;",
        &["secure_zero(&mut buf);"],
    ),
    (
        "fs/blockfs_volume/key_wrap.rs",
        "let mut buf = wrapped.key_and_tag;",
        &["secure_zero(&mut buf);"],
    ),
    (
        "fs/blockfs_volume/key_pick.rs",
        "let mut opened = unwrap(&kek, wrapped);",
        &["secure_zero(&mut kek);", "secure_zero(k);"],
    ),
    (
        "fs/blockfs_volume/key_pick.rs",
        "let (mut key, mut nonce) = ([0u8; 32], [0u8; 12]);",
        &["secure_zero(&mut kek);"],
    ),
    // The handover of a volume to the next boot: the key copied out of the
    // open volume, the key that wraps it for the handover, and this boot's
    // own key that opens it.
    (
        "fs/blockfs_volume/handover/prepare.rs",
        "let result = prepare_for(&key);",
        &["secure_zero(&mut key);"],
    ),
    (
        "fs/blockfs_volume/handover/prepare.rs",
        "let mut nonce = [0u8; 12];",
        &["secure_zero(&mut hk);"],
    ),
    (
        "fs/blockfs_volume/handover/seal.rs",
        "let mut buf = r.key_and_tag;",
        &["secure_zero(&mut buf);"],
    ),
    (
        "fs/blockfs_volume/handover/moved.rs",
        "let opened = match unwrap(&own, wrapped) {",
        &["secure_zero(&mut own);"],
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
        let src = read(file);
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
