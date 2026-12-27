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
//! `forge verify` checks a shipped run from its files alone: an honest run
//! passes, with the signer of its receipt named; a tree changed after the ship,
//! a receipt naming another package, or a signature from another key is
//! caught and named.

use std::fs;

use agent_forge::forge::audit;
use agent_forge::purse::{address, HostKeyring};
use nonos_secp256k1::public_key_from_secret;
use serde_json::Value;

use super::receipt_tests::{machine, OPERATOR};
use crate::project::{config, run_paying, script, GOOD};
use crate::scratch::Scratch;

fn shipped(signed: bool) -> Scratch {
    let mut cfg = config(false);
    let mut keyring = HostKeyring::default();
    if signed {
        cfg.machine = Some(machine());
        keyring.operator = Some(OPERATOR);
    }
    let (outcome, s) = run_paying(&mut script(&[GOOD]), &cfg, &mut keyring);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    s
}

fn edit_receipt(s: &Scratch, key: &str, value: String) {
    let at = s.path().join("run/package/RECEIPT.json");
    let mut r: Value = serde_json::from_slice(&fs::read(&at).unwrap_or_default())
        .unwrap_or_else(|e| panic!("{e}"));
    match key.split_once('.') {
        Some((a, b)) => r[a][b] = value.into(),
        None => r[key] = value.into(),
    }
    fs::write(&at, r.to_string()).unwrap_or_else(|e| panic!("{e}"));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_honest_run_verifies_and_names_its_signer() {
    let s = shipped(true);
    let out = audit(&s.path().join("run")).unwrap_or_else(|e| panic!("{e}"));
    let operator = public_key_from_secret(&OPERATOR).unwrap_or_else(|| panic!("no key"));
    let who: String = address(&operator).iter().map(|b| format!("{b:02x}")).collect();
    assert!(out.contains(&format!("signed by {who}")), "{out}");
    let plain = audit(&shipped(false).path().join("run")).unwrap_or_else(|e| panic!("{e}"));
    assert!(plain.ends_with("receipt  none\n"), "{plain}");
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_tree_changed_after_the_ship_is_caught() {
    let s = shipped(false);
    fs::write(s.path().join("run/package/tree/src/add.sh"), "echo 5\n")
        .unwrap_or_else(|e| panic!("{e}"));
    let err = audit(&s.path().join("run")).err();
    assert_eq!(err.as_deref(), Some("the tree on disk does not match"));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_receipt_for_another_package_or_from_another_key_is_caught() {
    let s = shipped(true);
    edit_receipt(&s, "statement.body", "00".repeat(32));
    assert_eq!(
        audit(&s.path().join("run")).err().as_deref(),
        Some("the receipt's body does not match")
    );
    let s = shipped(true);
    edit_receipt(&s, "signer", "11".repeat(20));
    assert_eq!(
        audit(&s.path().join("run")).err().as_deref(),
        Some("the receipt's signer does not match")
    );
}
