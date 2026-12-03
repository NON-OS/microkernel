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
//! Who reaches git credentials in the keyring, on the shipping gate
//! (capsule_keyring/src/protocol/gitcred_callers.rs) and the shipping
//! dispatcher and handlers, read from their source.

use nonos_gitcred::wire::{
    OPS, OP_CRED_ENROL, OP_CRED_INDEX, OP_CRED_LIST, OP_CRED_LOAD, OP_CRED_RELEASE, OP_CRED_REMOVE,
};

use crate::server::protocol::callers::callers;
use crate::server::protocol::gitcred_callers::gitcred_may_ask;
use crate::server::protocol::lock_callers::lock_may_ask;

const SHELL: u32 = 10;
const TERMINAL: [u32; 4] = [20, 21, 22, 23];
const WALLET: u32 = 13;
const SETTINGS: u32 = 12;

fn registry(name: &[u8]) -> Option<u32> {
    match name {
        b"desktop_shell" => Some(SHELL),
        b"app.terminal" => Some(TERMINAL[0]),
        b"app.terminal.1" => Some(TERMINAL[1]),
        b"app.terminal.2" => Some(TERMINAL[2]),
        b"app.terminal.3" => Some(TERMINAL[3]),
        b"app.nonos_wallet" => Some(WALLET),
        b"app.settings" => Some(SETTINGS),
        _ => None,
    }
}

#[test]
fn the_shell_keeps_credentials_and_only_a_terminal_asks_for_a_token() {
    let shell_ops = [OP_CRED_INDEX, OP_CRED_ENROL, OP_CRED_LOAD, OP_CRED_REMOVE, OP_CRED_LIST];
    let everyone =
        [SHELL, TERMINAL[0], TERMINAL[1], TERMINAL[2], TERMINAL[3], WALLET, SETTINGS, 99, 0];
    for pid in everyone {
        for op in shell_ops {
            assert_eq!(gitcred_may_ask(op, pid, registry), pid == SHELL, "op {op} pid {pid}");
        }
        assert_eq!(
            gitcred_may_ask(OP_CRED_RELEASE, pid, registry),
            TERMINAL.contains(&pid),
            "release pid {pid}"
        );
    }
    // A name that resolves to no process admits no one, pid 0 included.
    assert!(!gitcred_may_ask(OP_CRED_RELEASE, 0, |_| Some(0)));
    assert!(!gitcred_may_ask(OP_CRED_LIST, SHELL, |_| None));
}

#[test]
fn credential_ops_are_none_of_the_key_stores_or_the_locks_and_44_is_unused() {
    for op in 0..256u16 {
        let cred = OPS.contains(&op);
        assert_eq!(
            gitcred_may_ask(op, SHELL, registry) || gitcred_may_ask(op, TERMINAL[0], registry),
            cred,
            "op {op}"
        );
        if cred {
            assert_eq!(callers(op), None, "op {op} is also a key store op");
            assert!(!lock_may_ask(op, SHELL, registry), "op {op} is also a lock op");
        }
    }
    assert!(!OPS.contains(&44), "44 was CONSENT and stays unused");
}

#[test]
fn dispatch_gates_credentials_before_any_handler_and_release_asks_at_the_call() {
    let dispatch = include_str!("../../capsule_keyring/src/server/dispatch.rs");
    let start = dispatch.find("pub fn dispatch(").expect("dispatch moved");
    let body = &dispatch[start..];
    let gate = body.find("gitcred_may_ask(req.op, sender_pid,").expect("no credential gate");
    let handle = body.find("crate::gitcred::handle(").expect("no credential handler");
    let key_gate = body.find("key_gate::allowed").expect("key gate moved");
    let matched = body.find("match req.op").expect("match moved");
    assert!(gate < handle && handle < key_gate && key_gate < matched);
    let handlers = include_str!("../../capsule_keyring/src/gitcred/handlers.rs");
    let release = &handlers[handlers.find("fn release(").expect("release moved")..];
    // The capability is asked at the call, and the grant for exactly the host
    // the table then matches.
    assert!(release.contains("may: mk_cap_check(sender, CAP_KEYRING),"));
    assert!(release.contains("granted: granted(sender, host),"));
    assert!(release.contains("table.release(asker, scheme, host, path, today())"));
    assert!(handlers.contains("const CAP_KEYRING: u64 = 1 << 28;"));
    // The pid in the body must be the sender's, for every op.
    assert!(handlers.contains("resolve_caller(pid, sender).is_none()"));
    // Every reply body is wiped once encoded.
    assert!(handlers
        .contains("let reply = encode_response(req.seq, status, &body);\n    wipe(&mut body);"));
    // An enrolment that cannot be sealed still answers its slot and
    // generation, and no blob; a removal that cannot seal the index has
    // already emptied the slot.
    let enrol = &handlers[handlers.find("fn enrol(").expect("enrol moved")..];
    let enrol = &enrol[..enrol.find("\n}\n").unwrap()];
    let pushed = enrol.find("out.extend_from_slice(&generation.to_le_bytes());").unwrap();
    let unsealed = enrol.find("return (E_SEAL, out);").expect("E_SEAL answer moved");
    assert!(pushed < unsealed && !enrol.contains("(E_SEAL, Vec::new())"));
    let remove = &handlers[handlers.find("fn remove(").expect("remove moved")..];
    assert!(
        remove.find("table.remove(slot, generation)").unwrap()
            < remove.find("sealed_index(table)").unwrap()
    );
    // The kernel is asked, for the sender and exactly that host, and its
    // answer goes through the one rule below.
    let grant = include_str!("../../capsule_keyring/src/gitcred/grant.rs");
    assert!(grant.contains(
        "pub fn granted(pid: u32, host: &[u8]) -> bool {\n    allowed(mk_workbench_of(pid, host).map(|w| (w.id, w.granted)))\n}"
    ));
}

#[test]
fn keyring_is_the_mask_the_abi_gives_it() {
    let caps = include_str!("../../../abi/caps.toml");
    let line = caps
        .lines()
        .find(|l| l.trim_start().starts_with("KEYRING "))
        .expect("KEYRING not in abi/caps.toml");
    let hex = line.split('=').nth(1).unwrap().trim().trim_start_matches("0x").replace('_', "");
    let mask = u64::from_str_radix(&hex, 16).unwrap();
    assert_eq!(mask, 1 << 28, "the handler's CAP_KEYRING must equal abi/caps.toml's KEYRING");
}

#[test]
fn credentials_refuse_to_build_over_an_unbound_vault_root() {
    let seal = include_str!("../../capsule_keyring/src/gitcred/seal.rs");
    assert!(seal.contains("const _: () = assert!(\n    nonos_vault::ROOT_LABEL[0] == 1,"));
    let module = include_str!("../../capsule_keyring/src/gitcred/mod.rs");
    assert!(module.contains("can never read a token"));
}

#[path = "../../capsule_keyring/src/gitcred/grant_rule.rs"]
mod grant_rule;

#[test]
fn a_credential_goes_only_to_a_workbench_the_kernel_says_holds_the_grant() {
    use grant_rule::allowed;
    assert!(allowed(Ok((7, true))));
    // In no workbench, even with the byte set: refused.
    assert!(!allowed(Ok((0, true))));
    // In a workbench that holds no grant (or is paused or revoked).
    assert!(!allowed(Ok((7, false))));
    assert!(!allowed(Ok((0, false))));
    // Any error from the call: EPERM, EINVAL.
    for errno in [-1, -22, -38, i64::MIN] {
        assert!(!allowed(Err(errno)), "{errno}");
    }
}
