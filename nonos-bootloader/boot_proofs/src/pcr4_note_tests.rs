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

//! The value of PCR 4 is logged only where it has to be approved.

use crate::security::tpm_nv::approvals::{Approvals, DEV_MAGIC, MAGIC};
use crate::security::tpm_nv::pcr4_note::pcr4_note;
use crate::security::tpm_nv::policy_digest::{approved, TPM_CC_NV_INCREMENT};

const HERE: [u8; 32] = [0xAB; 32];
const ELSEWHERE: [u8; 32] = [0xCD; 32];

fn approving(magic: &[u8; 8], pcr4: &[u8; 32]) -> Approvals {
    let mut file = magic.to_vec();
    file.extend_from_slice(&TPM_CC_NV_INCREMENT.to_be_bytes());
    file.extend_from_slice(&approved(TPM_CC_NV_INCREMENT, pcr4));
    file.extend_from_slice(&[0x11; 64]);
    Approvals::parse(&file).unwrap()
}

fn tells(line: &str) -> bool {
    line.contains("abab")
}

#[test]
fn a_release_with_approvals_says_covered_or_not_and_no_value() {
    let covered = pcr4_note(&approving(MAGIC, &HERE), &HERE);
    assert!(covered.covered && covered.line.contains("is covered"));
    let other = pcr4_note(&approving(MAGIC, &ELSEWHERE), &HERE);
    assert!(!other.covered && other.line.contains("held, not raised"));
    assert!(!tells(&covered.line) && !tells(&other.line));
}

#[test]
fn a_loader_still_to_be_approved_says_the_value() {
    // The form tools/nonos-dev-floor-approve reads.
    let value = format!("floor PCR 4 {}", "ab".repeat(32));
    for approvals in [Approvals::NONE, Approvals::parse(MAGIC).unwrap()] {
        let note = pcr4_note(&approvals, &HERE);
        assert!(!note.covered && note.line.starts_with(&value));
    }
    for pcr4 in [HERE, ELSEWHERE] {
        assert!(pcr4_note(&approving(DEV_MAGIC, &pcr4), &HERE).line.starts_with(&value));
    }
}
