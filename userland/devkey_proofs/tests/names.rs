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
//! The app name, held to the kernel strip rule and read once: the keyring
//! takes the names the kernel publish ask takes, no more and no fewer, and
//! the name on the strip, the name the key is derived from and the name of
//! the kept proposal are one value, so approving one app can never sign a
//! release by the key of another.

/* The kernel publish ask itself, so the keyring is held to its own text. */
#[path = "../../../src/security/workbench/ask/publish.rs"]
mod kernel_publish;

use devkey_proofs::flow::ask;
use devkey_proofs::pending::Pending;
use kernel_publish::{app_named as kernel, binds, digest_prefix, MAX_APP};
use nonos_devkey::wire::{app_named, APP_MAX};

fn kernel_takes(name: &[u8]) -> bool {
    kernel(name, &mut [0u8; MAX_APP]).is_some()
}

#[test]
fn the_keyring_takes_exactly_the_names_the_kernel_strip_takes() {
    assert_eq!(APP_MAX, MAX_APP);
    for b in 0..=255u8 {
        assert_eq!(app_named(&[b]), kernel_takes(&[b]), "byte {b:#04x}");
        let mid = [b'a', b, b'z'];
        assert_eq!(app_named(&mid), kernel_takes(&mid), "byte {b:#04x} inside");
    }
    for len in [0, 1, 32, 33] {
        let name = vec![b'n'; len];
        assert_eq!(app_named(&name), kernel_takes(&name), "length {len}");
    }
    assert!(!app_named(b"a\"b") && !app_named(b"a\\b") && app_named(b"a b"));
}

const SUM: Option<(&str, &str, [u8; 32])> = Some(("alpha", "alpha-0011223344556677", [9; 32]));

#[test]
fn a_proposal_named_other_than_its_key_is_never_asked_for() {
    let mut t = Pending::new();
    let mut asked = false;
    let r = ask(&mut t, 7, b"kept", SUM, b"beta", [4; 16], 1_000, |_, _, _, _| {
        asked = true;
        Ok(1)
    });
    assert_eq!((r, asked), (Err(-22), false), "the strip never shows alpha for the key of beta");
    assert!(t.find(1).is_none());
}

#[test]
fn the_strip_the_key_and_the_kept_proposal_share_one_name() {
    let mut t = Pending::new();
    let mut shown = Vec::new();
    let r = ask(&mut t, 7, b"kept", SUM, b"alpha", [4; 16], 1_000, |_, _, _, app| {
        shown = app.to_vec();
        Ok(1)
    });
    assert_eq!(r, Ok(1));
    assert_eq!(shown, b"alpha", "the name on the strip");
    let e = t.find(1).unwrap();
    assert!(binds(&[9; 32], &[4; 16], &e.digest, &e.nonce), "the poll answers its own ask");
    assert!(!binds(&[9; 32], &[5; 16], &e.digest, &e.nonce));
    assert_eq!(digest_prefix(&e.digest), u64::from_be_bytes([9; 8]), "the digest shown");
    assert_eq!(t.find(1).map(|e| e.app.clone()), Some(b"alpha".to_vec()), "the name kept");
}

const HANDLE: &str = include_str!("../../capsule_keyring/src/devkey/handle.rs");

#[test]
fn the_keyring_reads_the_name_once_from_the_proposal_and_keys_by_it() {
    let at = |n: &str| HANDLE.find(n).unwrap_or_else(|| panic!("{n}"));
    assert!(HANDLE.contains("decode_entry_document(p)"));
    assert!(HANDLE.contains("app_named(&app).then_some(app).ok_or(EINVAL)"));
    assert!(at("let app = match app_of(&body)") < at("keypair(&root, &app)"));
    assert!(
        HANDLE.contains("Body::Proposal(proposal) => ask(req.seq, &key, &who, proposal, &app),")
    );
}
