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
//! The receipt of a shipped run is the NOX contracts' RECEIPT Statement, signed by the keyring
//! for the machine the run names: its type hashes to the typehash the contracts pinned,
//! its body is the package the log shipped, its subject the graph, and the
//! signature recovers to the address of the operator. With no key to sign, the
//! run does not claim it shipped.

use std::fs;

use agent_forge::forge::ForgeError;
use agent_forge::purse::{address, digest, keccak, HostKeyring, Machine, STATEMENT_TYPE};
use agent_graph::encode::graph_hash;
use agent_graph::event::Event;
use agent_graph::parse;
use nonos_nox_config::{domain_words_at, BOND};
use nonos_secp256k1::{public_key_from_secret, recover_public_key, RecoverableSignature};
use serde_json::Value;

use crate::project::{config, log, run_paying, script, GOOD};

/// Pinned in abi/NOX_WORK_V1.md section 4.
const TYPEHASH: &str = "bf243e78bed2fab9e21076f3679039139c8f60480e9ef6b286d9ccb06e7154e0";
/// A scratch operator key, for this proof alone.
pub(super) const OPERATOR: [u8; 32] = [0x42; 32];
const CHAIN: u64 = 11_155_111;
const BOND_AT: [u8; 20] = [0xbb; 20];

pub(super) fn machine() -> Machine {
    Machine {
        id: [7; 32],
        release: [8; 32],
        attestation: 0,
        chain_id: CHAIN,
        contract: Some(BOND_AT),
    }
}

fn h(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn bytes<const N: usize>(v: &Value) -> [u8; N] {
    let t = v.as_str().unwrap_or_default();
    let mut out = [0u8; N];
    for (i, o) in out.iter_mut().enumerate() {
        *o = t.get(2 * i..2 * i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(0);
    }
    out
}

#[test]
fn the_statement_type_and_domain_are_the_ones_w5_pinned() {
    assert_eq!(h(&keccak(STATEMENT_TYPE.as_bytes())), TYPEHASH);
    assert_eq!(keccak(BOND.name.as_bytes()), BOND.name_hash);
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_shipped_run_carries_a_receipt_its_operator_signed() {
    let mut cfg = config(false);
    cfg.machine = Some(machine());
    let mut keyring = HostKeyring { operator: Some(OPERATOR), ..HostKeyring::default() };
    let (outcome, s) = run_paying(&mut script(&[GOOD]), &cfg, &mut keyring);
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let Some(Event::Shipped { package, .. }) = log(s.path()).last().map(|r| r.event.clone()) else {
        panic!("the log ends in no ship")
    };
    let text = fs::read(s.path().join("run/graph.txt")).unwrap_or_default();
    let graph = graph_hash(&parse(&text).unwrap_or_else(|e| panic!("{}", e.why)));
    let r: Value = serde_json::from_slice(
        &fs::read(s.path().join("run/package/RECEIPT.json")).unwrap_or_default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let st = &r["statement"];
    assert_eq!((st["kind"].as_u64(), st["seq"].as_u64()), (Some(2), Some(0)));
    assert_eq!(bytes::<32>(&st["body"]), package);
    assert_eq!(bytes::<32>(&st["subject"]), graph);
    assert_eq!(r["typehash"].as_str(), Some(TYPEHASH));
    let separator = keccak(&domain_words_at(&BOND, CHAIN, BOND_AT));
    assert_eq!(bytes::<32>(&r["domainSeparator"]), separator);
    let d = digest(&separator, &bytes(&r["structHash"]));
    assert_eq!(bytes::<32>(&r["digest"]), d);
    let sig: [u8; 65] = bytes(&r["signature"]);
    let (mut rr, mut ss) = ([0u8; 32], [0u8; 32]);
    rr.copy_from_slice(&sig[..32]);
    ss.copy_from_slice(&sig[32..64]);
    // Low s, as the chain and the keyring both require.
    assert!(ss[0] < 0x80, "{}", h(&ss));
    let rec = RecoverableSignature { r: rr, s: ss, recovery_id: sig[64] - 27 };
    let public = recover_public_key(&d, &rec).unwrap_or_else(|| panic!("no key recovers"));
    let operator = public_key_from_secret(&OPERATOR).unwrap_or_else(|| panic!("no key"));
    assert_eq!(address(&public), address(&operator));
    assert_eq!(bytes::<20>(&r["signer"]), address(&operator));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn with_no_key_to_sign_the_run_does_not_claim_it_shipped() {
    let mut cfg = config(false);
    cfg.machine = Some(machine());
    let (outcome, s) = run_paying(&mut script(&[GOOD]), &cfg, &mut HostKeyring::default());
    assert!(matches!(outcome, Err(ForgeError::Receipt(_))), "{outcome:?}");
    assert!(!log(s.path()).iter().any(|r| matches!(r.event, Event::Shipped { .. })));
}
