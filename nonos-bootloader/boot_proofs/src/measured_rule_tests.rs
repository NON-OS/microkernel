// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Measured boot is active only with the probe in, a SHA-256 bank and a
//! crypto-agile event log; a TPM with a SHA-1 bank alone, or no log, is not
//! (NKA-2026-068).

#[path = "../../src/security/check/measured_rule.rs"]
mod measured_rule;

use measured_rule::{measured, Tcg2State, SHA256_BANK};

const SHA1_BANK: u32 = 0x0000_0001;

/// Every bank mask of the five TCG2 algorithms, with and without a log and
/// the probe.
#[test]
fn active_exactly_with_the_probe_a_sha256_bank_and_an_agile_log() {
    for banks in 0u32..32 {
        for agile_log in [false, true] {
            for probe in [false, true] {
                let want = probe && banks & SHA256_BANK != 0 && agile_log;
                let state = Tcg2State { banks: Some(banks), agile_log };
                assert_eq!(measured(probe, &state), want, "{banks:#x} {agile_log} {probe}");
            }
        }
    }
    assert!(!measured(true, &Tcg2State { banks: None, agile_log: true }), "banks unanswered");
}

#[test]
fn the_finding_s_tpm_a_sha1_bank_alone_is_not_measuring() {
    assert!(!measured(true, &Tcg2State { banks: Some(SHA1_BANK), agile_log: false }));
    assert!(!measured(true, &Tcg2State { banks: Some(SHA1_BANK), agile_log: true }));
}

#[test]
fn the_check_asks_the_rule_after_the_probe() {
    let src = include_str!("../../src/security/check/tpm.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    let probe = at("extend_pcr_measurement(st, PCR_BOOTLOADER, test_data)");
    let rule = at("if measured(true, &state) {");
    assert!(probe < rule && rule < usize::MAX);
}
