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

//! Where the kernel applies the list, read from its sources.

const PREFLIGHT: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs");
const GATE: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/runner/peers_gate.rs");
const RECORD: &str =
    include_str!("../../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs");
const CHECK: &str = include_str!("../../../../src/services/registry/peers_check.rs");
const INBOX: &str = include_str!("../../../../src/services/registry/peers_inbox.rs");
const SIGNED: &str = include_str!("../../../../src/services/registry/peers_signed.rs");
const REPLY: &str = include_str!("../../../../src/syscall/microkernel/ipc/reply_dest_facts.rs");
const LOOKUP: &str = include_str!("../../../../src/syscall/microkernel/ipc/lookup.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or(usize::MAX)
}

#[test]
fn spawn_takes_the_list_or_refuses_a_v3_manifest_outside_development() {
    let taken = at(PREFLIGHT, "super::peers_gate::peers(&verification.0.manifest, spec.name)?");
    let built = at(PREFLIGHT, "Ok(Preflighted {");
    assert!(taken < built && built < usize::MAX, "the gate runs before the spawn is preflighted");
    assert!(GATE.contains("listless_admitted(cfg!(feature = \"nonos-dev-attest\"))"));
    assert!(GATE.contains("Err(SpawnError::NoPeerList)"));
    assert!(RECORD.contains("crate::process::set_ipc_peers(pid, peers.clone());"));
}

#[test]
fn every_started_send_asks_the_list_and_says_a_refusal() {
    let local = at(CHECK, "if peers_local::held_from(target) {");
    let signed = at(CHECK, "if !super::peers_signed::admits_send(target) {");
    let lookup = at(CHECK, "let ep = lookup_service(target);");
    assert!(
        local < signed && signed < lookup && lookup < usize::MAX,
        "by name, before anything else"
    );
    assert!(INBOX.contains("caller_may_answer_pid(dest) && super::peers_signed::admits_pid(dest)"));
    assert_eq!(
        SIGNED.matches("\"[CAP-DENY]").count(),
        3,
        "by lookup, by name and by pid, each said"
    );
    assert!(SIGNED.contains("[CAP-DENY] pid={} ({}) lookup {}: not on its signed peer list"));
    assert!(SIGNED.contains("ipc to pid {} ({}): serves nothing"), "both ends named");
    assert!(LOOKUP.contains("signed_list_lookup(name)"), "a lookup learns only listed names");
}

#[test]
fn a_reply_to_a_caller_is_not_held_to_the_signed_list() {
    assert!(REPLY.contains("caller_may_answer_pid(caller)"));
    assert!(!REPLY.contains("caller_may_reach_pid"));
}
