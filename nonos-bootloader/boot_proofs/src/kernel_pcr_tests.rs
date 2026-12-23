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

//! PCR 9 holds the kernel that starts, extended at one place on every path:
//! after the last check of a kernel, before the event log is copied for it.

const PIPELINE: &str = include_str!("../../src/entry/pipeline.rs");
const GATE: &str = include_str!("../../src/boot/attestation/kernel_gate.rs");
const MEASURE: &str = include_str!("../../src/boot/attestation/kernel_pcr.rs");

#[test]
fn pcr_9_is_extended_once_with_the_kernel_that_starts() {
    let body = &PIPELINE[PIPELINE.find("pub fn run_verified_boot(").expect("the pipeline")..];
    let calls: Vec<usize> = body.match_indices("measure_kernel(").map(|(at, _)| at).collect();
    let [at] = calls[..] else { panic!("extended at {} places", calls.len()) };
    let line = body[..at].rfind('\n').expect("a line") + 1;
    let before = &body[line..at];
    assert_eq!(before, " ".repeat(8), "inside the TPM check alone");
    assert!(body[..line].trim_end().ends_with("if security.measured_boot_active {"));
    assert!(body[..line].trim_end().rfind("\n    if security").is_some());
    for kernel in ["run_kernel_load(", "run_crypto_verification(", "attest_kernel("] {
        assert!(body.rfind(kernel).expect(kernel) < at, "{kernel} after the measurement");
    }
    assert!(at < body.find("boot_evidence(").expect("the log copy"));
}

#[test]
fn checking_a_kernel_extends_nothing() {
    assert!(!GATE.contains("extend_pcr") && !GATE.contains("measure_kernel"));
    assert_eq!(MEASURE.matches("extend_pcr_measurement(").count(), 1);
}

#[test]
fn a_kernel_checked_under_stricter_rules_is_attested_again() {
    let hardened = PIPELINE.find("SecurityMode::Hardened).0;").expect("the second check");
    let next = PIPELINE[hardened..].find("attest_kernel(").expect("its verdict");
    assert!(PIPELINE[hardened..hardened + next].len() < 80);
}

/// Each check starts the lines of the screen anew, IMAGE among them, so what
/// settles that line runs again after every one of them.
#[test]
fn every_check_of_a_kernel_is_followed_by_its_image() {
    let body = &PIPELINE[PIPELINE.find("pub fn run_verified_boot(").expect("the pipeline")..];
    let checks: Vec<usize> =
        body.match_indices("run_crypto_verification(").map(|(at, _)| at).collect();
    assert_eq!(checks.len(), 3);
    for (i, at) in checks.iter().enumerate() {
        let end = checks.get(i + 1).copied().unwrap_or(body.len());
        let parsed = body[*at..end].find("kernel_image = run_elf_parse(").expect("parsed again");
        let between = &body[*at..at + parsed];
        assert!(!between.contains("}\n"), "check {i}: in the same branch");
    }
}
