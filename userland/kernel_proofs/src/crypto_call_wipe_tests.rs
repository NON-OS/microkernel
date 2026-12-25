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

//! The key, private value or key-bearing frame a crypto call copies in from
//! a program, and a secret it is handed back, are wiped in the frame of the call on every
//! way out, read from src as it ships: from where the value is held to its
//! wipe there is no return and no `?`, the work that may refuse runs in a
//! function of its own whose answer is kept, and the answer is given only
//! once the wipe is done. The values are never read: only the code.

/// The file under src/syscall/dispatch/crypto, the function in it, where
/// the value is held from, the call it is used in, and its wipe.
const CALLS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "aead/encrypt.rs",
        "pub fn handle_crypto_encrypt(",
        "let mut key = match copy::read_array::<32>(key_ptr) {",
        "let done = seal_with(",
        "crate::crypto::secure_zero(&mut key);",
    ),
    (
        "aead/decrypt.rs",
        "pub fn handle_crypto_decrypt(",
        "let mut key = match copy::read_array::<32>(key_ptr) {",
        "let done = open_with(",
        "crate::crypto::secure_zero(&mut key);",
    ),
    (
        "aead/decrypt.rs",
        "fn open_with(",
        "Ok(mut pt) => {",
        "let done = copy::write_result(plaintext_ptr, &pt);",
        "crate::crypto::secure_zero(&mut pt);",
    ),
    (
        "aead/encrypt_aad.rs",
        "pub fn handle_crypto_encrypt_aad(",
        "let mut key = match copy::read_array::<32>(key_ptr) {",
        "let done = seal_with(",
        "crate::crypto::secure_zero(&mut key);",
    ),
    (
        "aead/decrypt_aad.rs",
        "pub fn handle_crypto_decrypt_aad(",
        "let mut key = match copy::read_array::<32>(key_ptr) {",
        "let done = open_with(",
        "crate::crypto::secure_zero(&mut key);",
    ),
    (
        "aead/decrypt_aad.rs",
        "fn open_with(",
        "Ok(mut pt) => {",
        "let done = copy::write_result(plaintext_ptr, &pt);",
        "crate::crypto::secure_zero(&mut pt);",
    ),
    (
        "primitives/hmac.rs",
        "pub fn handle_hmac_sha256(",
        "let mut key = match read_optional(key_ptr, key_len, MAX_KEY) {",
        "let done = tag_with(",
        "crate::crypto::secure_zero(&mut key);",
    ),
    (
        "primitives/hmac.rs",
        "fn tag_with(",
        "Ok(mut out) => {",
        "let done = copy::write(out_ptr, &out);",
        "crate::crypto::secure_zero(&mut out);",
    ),
    (
        "primitives/hkdf.rs",
        "pub fn handle_hkdf_sha256(",
        "let mut frame = match copy::read_vec(frame_ptr, frame_len, MAX_FRAME) {",
        "let done = derive_with(",
        "crate::crypto::secure_zero(&mut frame);",
    ),
    (
        "primitives/hkdf.rs",
        "fn derive_with(",
        "Ok(mut out) => {",
        "let done = copy::write(out_ptr, &out);",
        "crate::crypto::secure_zero(&mut out);",
    ),
    (
        "primitives/ecdh.rs",
        "pub fn handle_x25519_public(",
        "let mut private = match copy::read_array::<32>(private_ptr) {",
        "let done = match client::x25519_public(&private) {",
        "crate::crypto::secure_zero(&mut private);",
    ),
    (
        "primitives/ecdh.rs",
        "pub fn handle_x25519_shared(",
        "let mut private = match copy::read_array::<32>(private_ptr) {",
        "let done = shared_with(&private, public_ptr, out_ptr);",
        "crate::crypto::secure_zero(&mut private);",
    ),
    (
        "primitives/ecdh.rs",
        "fn shared_with(",
        "Ok(mut out) => {",
        "let done = copy::write(out_ptr, &out);",
        "crate::crypto::secure_zero(&mut out);",
    ),
];

/// The 32-byte values a call reads from a program that are public, by file
/// and line: the peer's X25519 value.
const PUBLIC: &[(&str, &str)] =
    &[("primitives/ecdh.rs", "let public = match copy::read_array::<32>(public_ptr) {")];

fn read(file: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../src/syscall/dispatch/crypto")
        .join(file);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn at(text: &str, needle: &str, file: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("{file}: missing `{needle}`"))
}

#[test]
fn each_value_is_wiped_in_its_frame_on_every_way_out() {
    for &(file, scope, held, used, wipe) in CALLS {
        let whole = read(file);
        let src = &whole[at(&whole, scope, file)..];
        let h = at(src, held, file);
        // A value read from the program is held once the read's own refusal
        // has answered; one handed back, from the arm that takes it.
        let from = match held.starts_with("let ") {
            true => h + at(&src[h..], "};", file) + 2,
            false => h + held.len(),
        };
        if held.starts_with("let ") {
            // The read's own refusal is its one way out: its match passes the
            // value on and does nothing else.
            let arms: Vec<&str> = src[h + held.len()..from - 2].split_whitespace().collect();
            assert_eq!(
                arms.join(" "),
                "Ok(v) => v, Err(e) => return e,",
                "{file}: a way out in the read of the value"
            );
        }
        let u = at(src, used, file);
        let w = at(src, wipe, file);
        assert!(from <= u && u < w, "{file}: the value is used, then wiped");
        let span = &src[from..w];
        assert!(
            !span.contains("return") && !span.contains('?'),
            "{file}: a way out before the wipe"
        );
        let after = src[w + wipe.len()..].trim_start();
        let rest = after.strip_prefix("done").map(str::trim_start);
        assert!(
            rest.is_some_and(|r| r.starts_with('}')),
            "{file}: the answer is given only after the wipe"
        );
    }
}

/// Every file under src/syscall/dispatch/crypto, by its path there.
fn each_file(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("an entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            each_file(&path, root, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            let rel = path.strip_prefix(root).expect("under the root");
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn each_key_a_call_reads_is_one_held_above() {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/syscall/dispatch/crypto");
    let mut files = Vec::new();
    each_file(&root, &root, &mut files);
    let mut reads = 0;
    for file in &files {
        let src = read(file);
        for (i, line) in src.lines().enumerate() {
            let line = line.trim();
            if !line.contains("copy::read_array::<32>(") {
                continue;
            }
            reads += 1;
            if PUBLIC.iter().any(|&(f, public)| f == file && public == line) {
                continue;
            }
            assert!(
                CALLS.iter().any(|&(f, _, held, _, _)| f == file && held == line),
                "{file}:{}: a 32-byte value read from a program that no row holds to its wipe",
                i + 1
            );
        }
    }
    assert_eq!(reads, 7, "the 32-byte values the calls read from a program");
}

#[test]
fn a_fault_in_the_middle_of_a_key_is_wiped_before_efault() {
    for file in ["aead/copy.rs", "primitives/copy.rs"] {
        let whole = read(file);
        // The array reader, then the vector reader.
        for reader in ["fn read_array<", "fn read_vec("] {
            let src = &whole[at(&whole, reader, file)..];
            let fault = at(src, "if copy_from_user(ptr, &mut out).is_err() {", file);
            let wipe = at(&src[fault..], "crate::crypto::secure_zero(&mut out);", file) + fault;
            let refused = at(&src[fault..], "return Err(errno(14));", file) + fault;
            assert!(
                fault < wipe && wipe < refused,
                "{file} {reader}: the wipe comes before the refusal"
            );
            let ends = at(src, "\n}\n", file);
            assert!(refused < ends, "{file} {reader}: the refusal is the reader's own");
        }
    }
}
