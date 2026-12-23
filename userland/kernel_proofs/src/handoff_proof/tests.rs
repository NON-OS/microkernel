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

use super::loader::KernelProof::{self, PathOnly, Refused, Stark};
use super::proof_said::{may_start, proof_line, proof_said, PROOF_PATH_ONLY, PROOF_STARK};

const HANDOFF: &str = include_str!("../../../../nonos-bootloader/src/handoff/exit/handoff_init.rs");
const GATE: &str = include_str!("../../../../nonos-bootloader/src/boot/attestation/kernel_gate.rs");
const PREPARE: &str = include_str!("../../../../nonos-bootloader/src/boot/prepare/crypto.rs");
const CALL: &str = include_str!("../../../../src/syscall/microkernel/attest.rs");
const LOG: &str = include_str!("../../../../src/entry/security.rs");
const MAIN: &str = include_str!("../../../../src/kernel_core/init/entry/microkernel_main.rs");
const REFUSAL: &str = include_str!("../../../../src/kernel_core/init/entry/loader_refusal.rs");
const LIBC: &str = include_str!("../../../libc/src/attest.rs");
const SHELL: &str = include_str!("../../../nonos_shell/src/host/facts.rs");
const PROOFS: &str = include_str!("../../../capsule_about/src/about/data/proofs/judge/chain.rs");
const SPLASH: &str = include_str!("../../../capsule_boot_splash/src/attest_lines.rs");
const TERMINAL: &str = include_str!("../../../capsule_terminal/src/command/builtin/attest.rs");

/// As handoff_init.rs writes the two words for a verdict.
fn handed(proof: KernelProof) -> u8 {
    proof_said(u8::from(proof != Refused), proof.handed())
}

#[test]
fn the_kernel_says_what_the_loader_checked() {
    assert_eq!(handed(Refused), 0);
    assert_eq!(handed(PathOnly), PROOF_PATH_ONLY);
    assert_eq!(handed(Stark), PROOF_STARK);
    assert_eq!(proof_line(handed(Refused)), b"[NONOS] Kernel proof: NONE");
    assert_eq!(proof_line(handed(PathOnly)), b"[NONOS] Kernel proof: PATH ONLY, NO STARK");
    assert_eq!(proof_line(handed(Stark)), b"[NONOS] Kernel proof: STARK VERIFIED");
}

#[test]
fn stark_takes_both_words_of_the_loader_and_no_other_value() {
    for verified in 0..=255 {
        for proof in 0..=255 {
            let said = proof_said(verified, proof);
            assert_eq!(said == PROOF_STARK, (verified, proof) == (1, 1), "{verified} {proof}");
            assert_eq!(said == 0, verified == 0, "{verified} {proof}");
        }
    }
    // A loader older than the word leaves it zero.
    assert_eq!(proof_said(1, 0), PROOF_PATH_ONLY);
}

#[test]
fn a_release_starts_nothing_without_a_stark() {
    for verdict in [Refused, PathOnly, Stark] {
        assert_eq!(may_start(handed(verdict), true), verdict == Stark, "{verdict:?}");
        assert!(may_start(handed(verdict), false), "{verdict:?}");
    }
    for proof in (0..=255).filter(|p| *p != PROOF_STARK) {
        assert!(!may_start(proof_said(1, proof), true), "{proof}");
        assert!(may_start(proof_said(1, proof), false), "{proof}");
    }
}

#[test]
fn the_stop_is_before_init_and_only_a_release_has_it() {
    let asked = MAIN.find("loader_refusal::refuse_unproven_kernel();").expect("not asked");
    assert!(MAIN.find("refuse_unchecked_loader(").unwrap() < asked);
    assert!(asked < MAIN.find("create_process(\"init\"").unwrap());
    let rule = "if may_start(said, cfg!(feature = \"nonos-release\")) {\n        return;\n    }";
    assert!(REFUSAL.contains(rule));
    let none = "get_handoff().map_or(0, |h| proof_said(h.zk.verified, h.zk.proof));";
    assert!(REFUSAL.contains(none), "no hand-off is no STARK");
}

#[test]
fn how_the_kernel_was_built_is_no_part_of_the_answer() {
    assert!(CALL.contains("zk_verified: proof_said(h.zk.verified, h.zk.proof),"));
    assert!(LOG.contains("proof_line(proof_said(handoff.zk.verified, handoff.zk.proof))"));
    for source in [CALL, LOG, include_str!("../../../../src/boot/handoff/types/proof_said.rs")] {
        assert!(!source.contains("cfg"), "a build switch decides what is said");
    }
}

#[test]
fn the_verdict_of_the_check_is_the_one_handed_over() {
    assert!(GATE.contains("BootAttestationResult::verified(crypto.kernel_hash_full, crypto.proof)"));
    assert!(PREPARE.contains("zk_proof: params.attestation.proof,"));
    assert!(HANDOFF.contains("verified: c.zk_attested as u8,\n        proof: c.zk_proof.handed(),"));
}

#[test]
fn every_reader_gives_the_two_values_the_same_meaning() {
    for (source, stark, path) in [
        (LIBC, "ZK_STARK", "ZK_PATH_ONLY"),
        (SPLASH, "ZK_STARK", "ZK_PATH_ONLY"),
        (SHELL, "PROOF_STARK", "PROOF_PATH_ONLY"),
        (PROOFS, "STARK", "PATH_ONLY"),
    ] {
        assert!(source.contains(&format!("const {stark}: u8 = {PROOF_STARK};")), "{stark}");
        assert!(source.contains(&format!("const {path}: u8 = {PROOF_PATH_ONLY};")), "{path}");
    }
    assert!(TERMINAL.contains("out.writeln(proof_line(att.zk_verified));"));
}
