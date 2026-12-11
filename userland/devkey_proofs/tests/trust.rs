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
//! The five points the trust review checks in the developer key, each held
//! here: a versioned context and a length-prefixed name; an audit id that is
//! a hash prefix of the public key; the seed wiped on every path; the
//! kernel told of a withdraw before the ask is dropped; one ask per asker
//! before the kernel is asked (withdraw.rs proves the last by running it).

use devkey_proofs::derive::{material, CONTEXT};

const DERIVE: &str = include_str!("../../capsule_keyring/src/devkey/derive.rs");
const HANDLE: &str = include_str!("../../capsule_keyring/src/devkey/handle.rs");
const AUDIT: &str = include_str!("../../capsule_keyring/src/devkey/audit.rs");
const FLOW: &str = include_str!("../../capsule_keyring/src/devkey/flow.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("{head}"));
    let rest = &src[at..];
    &rest[..rest.find("\n}\n").expect("its end")]
}

#[test]
fn the_context_carries_a_version_and_the_name_its_length() {
    assert!(CONTEXT.starts_with("NONOS keyring developer key v2"));
    let root = [7u8; 32];
    let m = material(&root, b"abc");
    assert_eq!(&m[..32], &root);
    assert_eq!(&m[32..36], &3u32.to_le_bytes());
    assert_eq!(&m[36..], b"abc");
    let names: [&[u8]; 5] = [b"ab", b"abc", b"a", b"bc", b"a\0"];
    for (i, a) in names.iter().enumerate() {
        for b in &names[i + 1..] {
            let (ma, mb) = (material(&root, a), material(&root, b));
            assert!(!ma.starts_with(&mb) && !mb.starts_with(&ma), "{a:?} {b:?}");
        }
    }
}

#[test]
fn the_audit_id_is_a_prefix_of_the_hash_of_the_public_key() {
    assert!(HANDLE.contains("let id = key_id(&key.public);"));
    assert!(DERIVE.contains("*blake3::hash(public).as_bytes()"));
    assert!(AUDIT.contains("hex(&key_id[..ID_SHOWN])"));
    assert!(!HANDLE.contains("key.private") && !AUDIT.contains("private"), "no secret named");
}

#[test]
fn the_seed_and_its_material_are_wiped_on_every_path() {
    let kp = body(DERIVE, "pub fn keypair(");
    assert!(!kp.contains("return") && !kp.contains('?'), "no path leaves early");
    let made = kp.find("blake3::derive_key(CONTEXT, &material)").unwrap();
    let from = kp.find("KeyPair::from_seed(seed)").unwrap();
    assert!(made < kp.find("wipe(&mut material);").unwrap());
    assert!(from < kp.find("wipe(&mut seed);").unwrap());
    let root = body(HANDLE, "pub fn handle(");
    let derived = root.find("keypair(&root, &app)").unwrap();
    let wiped = root.find("crate::wipe::wipe(&mut root);").unwrap();
    assert!(derived < wiped && wiped - derived < 80, "the root is wiped right after");
}

#[test]
fn the_kernel_hears_a_withdraw_before_the_ask_is_dropped() {
    let w = body(FLOW, "pub fn withdraw(");
    let told = w.find("kernel_withdraw(ticket);").unwrap();
    let dropped = w.find("table.take(ticket);").unwrap();
    assert!(told < dropped);
    assert!(!w[told..dropped].contains("return"), "dropped whatever the kernel said");
}

#[test]
fn one_ask_per_asker_is_checked_before_the_kernel_is_asked() {
    let a = body(FLOW, "pub fn ask(");
    let held = a.find("table.holds(pid)").unwrap();
    let asked = a.find("kernel_ask(").unwrap();
    assert!(held < asked);
}
