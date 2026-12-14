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
//! Who may ask, what counts as the person saying yes, and the switch that
//! keeps a release keyring from answering, held to the shipping source.

use devkey_proofs::audit::line;
use devkey_proofs::callers::{terminal_of, TERMINALS};
use devkey_proofs::serial::next;
use nonos_devkey::wire::{OPS, OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE};

const HANDLE: &str = include_str!("../../capsule_keyring/src/devkey/handle.rs");
const ASKED: &str = include_str!("../../capsule_keyring/src/devkey/handle_publish.rs");
const DISPATCH: &str = include_str!("../../capsule_keyring/src/server/dispatch.rs");
const ALL: &str = include_str!("../../capsule_keyring/src/protocol/ops.rs");
const CARGO: &str = include_str!("../../capsule_keyring/Cargo.toml");
const MK: &str = include_str!("../../capsule_keyring/Capsule.mk");
const MAIN: &str = include_str!("../../capsule_keyring/src/main.rs");
const SERVER: &str = include_str!("../../capsule_keyring/src/server/mod.rs");

fn registry(name: &[u8]) -> Option<u32> {
    match name {
        b"app.terminal" => Some(20),
        b"app.terminal.3" => Some(23),
        b"app.nonos_wallet" => Some(13),
        b"desktop_shell" => Some(10),
        _ => None,
    }
}

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("no {needle}"))
}

#[test]
fn only_a_terminal_may_ask() {
    assert_eq!(terminal_of(20, registry), Some(&b"app.terminal"[..]));
    assert_eq!(terminal_of(23, registry), Some(&b"app.terminal.3"[..]));
    for foreign in [13, 10, 99, 0] {
        assert_eq!(terminal_of(foreign, registry), None, "pid {foreign}");
    }
    assert_eq!(terminal_of(0, |_| Some(0)), None, "pid 0 is never a caller");
    assert_eq!(TERMINALS.len(), 4);
}

#[test]
fn the_ops_are_their_own_and_routed_before_the_key_store() {
    assert_eq!((OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE), (60, 61, 62));
    assert_eq!(OPS, [60, 61, 62, 63, 64, 65]);
    for op in ["KEY", "PUBLISH", "PUBLISH_DONE", "PUBLISH_WITHDRAW", "QUOTE", "QUOTED"] {
        assert!(ALL.contains(&format!("nonos_devkey::wire::OP_DEV_{op},")), "{op}");
    }
    assert!(at(DISPATCH, "crate::devkey::OPS.contains") < at(DISPATCH, "key_gate::allowed"));
    assert!(at(DISPATCH, "gitcred_may_ask") < at(DISPATCH, "crate::devkey::OPS.contains"));
}

#[test]
fn the_caller_and_the_build_are_checked_before_the_root_is_touched() {
    let root = at(HANDLE, "machine_root()");
    assert!(at(HANDLE, "terminal_of(sender") < root);
    assert!(at(HANDLE, "resolve_caller(pid, sender)") < root);
    assert!(HANDLE.contains("crate::wipe::wipe(&mut root);"));
}

#[test]
fn a_release_build_has_no_signing_path() {
    let feature = &CARGO[at(CARGO, "dev-publish = [")..];
    let feature = &feature[..feature.find(']').unwrap()];
    let deps = ["nonos_ed25519", "nonos_dev_listing", "nonos_marketplace_abi", "blake3", "spin"];
    for dep in deps.iter().chain(&["nonos_receipt"]) {
        assert!(feature.contains(&format!("\"dep:{dep}\"")), "{dep} only with the feature");
        assert!(CARGO.contains(&format!("{dep} = {{")), "{dep}");
    }
    assert!(!CARGO.contains("default ="), "no default feature turns it on");
    assert!(MK.contains("CAPSULE_DEV_CARGO_FEATURES := dev-publish"));
    assert!(MAIN.contains("#[cfg(feature = \"dev-publish\")]\nmod devkey;"));
    assert!(DISPATCH.contains(
        "#[cfg(feature = \"dev-publish\")]\n    if crate::devkey::OPS.contains(&req.op) {"
    ));
    assert!(
        SERVER.contains("#[cfg(feature = \"dev-publish\")]\npub(crate) use registry::owner_of;")
    );
    assert!(
        DISPATCH.contains("_ => encode_response(req.seq, EINVAL, &[]),"),
        "60 to 65 as unknown ops"
    );
}

#[test]
fn the_audit_line_names_a_short_key_id_and_what_was_asked_and_nothing_secret() {
    let asked = Some(("app", "app-1", &[0xcd; 32]));
    let s = line(&[0xab; 32], asked, b"app.terminal", 20, "sealed");
    assert!(s.contains(&format!("dev key {} app", "ab".repeat(8))), "16 hex of the key id");
    assert!(!s.contains(&"ab".repeat(9)), "never the whole key id");
    assert!(s.contains(&"cd".repeat(32)));
    assert!(
        s.contains("app app release app-1") && s.contains("caller app.terminal pid 20: sealed")
    );
    let k = line(&[1; 32], None, b"app.terminal", 20, "public key given");
    assert!(k.contains(" key caller app.terminal"));
}

#[test]
fn each_publish_gets_a_serial_past_the_last() {
    assert_eq!(next(0, 1_000), 1_000, "the clock, first");
    assert_eq!(next(1_000, 1_000), 1_001, "the same millisecond");
    assert_eq!(next(5_000, 1_000), 5_001, "a clock that stepped back");
    assert_eq!(next(u64::MAX, 1), u64::MAX, "no wrap to a smaller one");
    assert!(ASKED.contains("super::serial::take(at)"), "the serial is the keyring own");
}
