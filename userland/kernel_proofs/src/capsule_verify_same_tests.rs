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

//! MkCapsuleVerify asks the image ceiling of the spawn gate and publisher
//! name rule, so the two cannot drift on either (NKA-2026-027).

const VERIFY: &str = include_str!("../../../src/syscall/microkernel/capsule_verify/verify.rs");
const PREFLIGHT: &str =
    include_str!("../../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs");
const PUBLISHER: &str =
    include_str!("../../../src/kernel_core/process_spawn/capsule_spawn/runner/publisher_gate.rs");

fn at(src: &str, s: &str) -> usize {
    src.find(s).unwrap_or(usize::MAX)
}

#[test]
fn both_paths_ask_the_one_image_ceiling() {
    let gate = "crate::security::image_ceiling::gate(install_caps, ceiling).is_err()";
    assert!(at(PREFLIGHT, gate) < usize::MAX);
    assert!(at(VERIFY, gate) < at(VERIFY, "super::gate::check(&manifest, elf, trailer)?"));
}

#[test]
fn both_paths_ask_the_one_publisher_name_rule() {
    assert!(at(PUBLISHER, "if takes_system_name(spec.name, spec.reply_inbox) {") < usize::MAX);
    assert!(at(PUBLISHER, "pub(crate) fn takes_system_name(") < usize::MAX);
    let ask = "if matches!(tier, Tier::Publisher) && takes_system_name(service.0, reply.0) {";
    assert!(at(VERIFY, ask) < at(VERIFY, "Ok(Verified {"));
    let gate_body = &PUBLISHER[..at(PUBLISHER, "pub(crate) fn takes_system_name(")];
    assert!(!gate_body.contains("is_system_name(n)"), "one copy of the rule");
}
