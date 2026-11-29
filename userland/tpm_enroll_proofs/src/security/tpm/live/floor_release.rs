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

//! The release's approvals of the floor's writes, made as the release makes
//! them (NKA-2026-006): `tools/nonos_policy/floor.py` computes each approved
//! policy and the digest to sign, as `nonos-policy-approve floor` does, and
//! the test signs it prehashed with a test P-256 key. Signing with the real
//! release key and measuring PCR 4 on the shipped platforms are release
//! steps; here the key is a test key and PCR 4 is the swtpm's own.

use std::process::Command;

use p256::ecdsa::signature::hazmat::PrehashSigner;
use p256::ecdsa::{Signature, SigningKey};

use super::swtpm::Swtpm;
use super::tools::{hex, tool};
use crate::loader_floor::approvals::{Approvals, MAGIC};
use crate::loader_floor::authorize::Policy;
use crate::loader_floor::policy_digest::{TPM_CC_NV_INCREMENT, TPM_CC_NV_WRITE, TPM_CC_NV_WRITE_LOCK};

const TOOLS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools");

const BRIDGE: &str = "import sys; sys.path.insert(0, sys.argv[1]); from nonos_policy import floor as f
a = f.approved(int(sys.argv[2]), bytes.fromhex(sys.argv[3])); print(a.hex(), f.a_hash(a).hex())";

fn bytes32(h: &str) -> [u8; 32] {
    let v: Vec<u8> = (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("hex")).collect();
    v.try_into().expect("32 bytes")
}

/// PCR 4 of the SHA-256 bank as the swtpm holds it now.
pub fn pcr4(t: &Swtpm) -> [u8; 32] {
    let out = String::from_utf8(tool(Some(t), "tpm2_pcrread", &["sha256:4"])).expect("text");
    let line = out.lines().find(|l| l.trim_start().starts_with("4 :")).expect("PCR 4 listed");
    bytes32(line.split("0x").nth(1).expect("a value").trim().to_lowercase().as_str())
}

/// The release tool's approved policy for `cc` at `pcr4`, and the digest the
/// release key signs.
fn approved(cc: u32, pcr4: &[u8; 32]) -> ([u8; 32], [u8; 32]) {
    let out = Command::new("python3").args(["-c", BRIDGE, TOOLS, &cc.to_string(), &hex(pcr4)]).output().expect("python3");
    assert!(out.status.success(), "release tool: {}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).expect("text");
    let (policy, digest) = text.trim().split_once(' ').expect("two values");
    (bytes32(policy), bytes32(digest))
}

/// The test release key `seed`, approving the floor's three writes at each
/// of `pcr4s`, as the loader reads them from floor.approval.
pub fn policy(seed: u8, pcr4s: &[[u8; 32]]) -> Policy {
    let key = SigningKey::from_bytes(&[seed; 32].into()).expect("key");
    let mut file = MAGIC.to_vec();
    for pcr4 in pcr4s {
        for cc in [TPM_CC_NV_INCREMENT, TPM_CC_NV_WRITE, TPM_CC_NV_WRITE_LOCK] {
            let (policy, digest) = approved(cc, pcr4);
            let sig: Signature = key.sign_prehash(&digest).expect("signed");
            file.extend_from_slice(&cc.to_be_bytes());
            file.extend_from_slice(&policy);
            file.extend_from_slice(&sig.r().to_bytes());
            file.extend_from_slice(&sig.s().to_bytes());
        }
    }
    let point = key.verifying_key().to_encoded_point(false);
    let part = |b: &[u8]| -> [u8; 32] { b.try_into().expect("32 bytes") };
    Policy {
        key_x: part(point.x().expect("x")),
        key_y: part(point.y().expect("y")),
        approvals: Approvals::parse(&file).expect("the tool's file"),
    }
}

/// The test release policy at the swtpm's present PCR 4.
pub fn here(t: &Swtpm) -> Policy {
    policy(7, &[pcr4(t)])
}

/// The key the build staged as the kernel's release key is the test key the
/// approvals are signed with, so the kernel's name check sees the loader's
/// pair as its own.
#[test]
fn the_staged_release_key_is_the_test_key() {
    let p = policy(7, &[]);
    assert_eq!(crate::security::tpm::device_secret::release_key(), Some((p.key_x, p.key_y)));
}

/// The loader's PCR_Read of PCR 4 reads what tpm2-tools reads, before and
/// after the PCR moves.
#[test]
fn the_loaders_pcr_4_is_the_tpms() {
    let Some(t) = Swtpm::start("the_loaders_pcr_4_is_the_tpms") else {
        return;
    };
    let submit = |cmd: &[u8], out: &mut [u8]| {
        // SAFETY: the test's own swtpm, over TCP.
        unsafe { crate::security::tpm::transact(cmd, out) }.ok()
    };
    assert_eq!(crate::loader_floor::pcr4::pcr4_with(submit), Some(pcr4(&t)));
    tool(Some(&t), "tpm2_pcrextend", &["4:sha256=0000000000000000000000000000000000000000000000000000000000000004"]);
    assert_eq!(crate::loader_floor::pcr4::pcr4_with(submit), Some(pcr4(&t)), "after an extend");
}

/// The tool's --dev file is the loader's dev form: marked, same entries.
#[test]
fn the_tools_dev_file_is_marked_for_the_loader() {
    let bridge = "import sys; sys.path.insert(0, sys.argv[1]); from nonos_policy import floor as f
s = lambda d: (bytes(32), bytes(32)); p = bytes(32)
sys.stdout.write(f.approvals(s, [p], dev=True).hex() + ' ' + f.approvals(s, [p]).hex())";
    let out = Command::new("python3").args(["-c", bridge, TOOLS]).output().expect("python3");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).expect("text");
    let (dev, release) = text.split_once(' ').expect("two files");
    let bytes = |h: &str| -> Vec<u8> { (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("hex")).collect() };
    let (d, r) = (Approvals::parse(&bytes(dev)).expect("dev"), Approvals::parse(&bytes(release)).expect("release"));
    assert!(d.dev() && !r.dev());
    assert_eq!(&bytes(dev)[8..], &bytes(release)[8..], "the same entries");
}
