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

//! The start entries of floor.approval as the release tool writes them
//! (nonos-policy-approve floor --start), signed by the test release key.

use p256::ecdsa::signature::hazmat::PrehashSigner;
use p256::ecdsa::{Signature, SigningKey};
use std::process::Command;

use super::floor_release::policy;
use crate::loader_floor::approvals::Approvals;
use crate::loader_floor::authorize::Policy;

const TOOLS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools");

/// `floor.approvals` with no PCR 4 and the starts, each signature left as the
/// digest and zeros for this test to sign.
const BRIDGE: &str = "import sys; sys.path.insert(0, sys.argv[1])
from nonos_policy import floor
print(floor.approvals(lambda d: (d, bytes(32)), [], starts=True).hex())";

/// The test release key approving a start on any machine, and nothing else.
pub fn start_only() -> Policy {
    let out = Command::new("python3").args(["-c", BRIDGE, TOOLS]).output().expect("python3");
    assert!(out.status.success(), "release tool: {}", String::from_utf8_lossy(&out.stderr));
    let hex = String::from_utf8(out.stdout).expect("text");
    let hex = hex.trim();
    let byte = |i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex");
    let mut file: Vec<u8> = (0..hex.len()).step_by(2).map(byte).collect();
    let key = SigningKey::from_bytes(&[7; 32].into()).expect("key");
    for entry in file[8..].chunks_exact_mut(100) {
        let sig: Signature = key.sign_prehash(&entry[36..68]).expect("signed");
        entry[36..].copy_from_slice(&sig.to_bytes());
    }
    Policy { approvals: Approvals::parse(&file).expect("three entries"), ..policy(7, &[]) }
}
