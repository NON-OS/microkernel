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

//! What raw access to the TPM gives a program that is not the kernel, on the
//! same boot (NKA-2026 finding candidate: the TPM register window was
//! grantable to capsules). The kernel's derivations are a fixed sequence
//! over public inputs: CreatePrimary under the owner with a template whose
//! policy is PolicyPCR over PCRs 0, 4, 7 and 9 as they stand, then HMAC of a
//! label in a session that satisfies it. The labels are public too: the
//! kernel's own are a zero byte and a name, a bound label carries the BLAKE3
//! of a namespace string. tpm2-tools stands in for such a program here, with
//! no code of the kernel's, and gets the kernel's keys.

use super::dir::Dir;
use super::swtpm::Swtpm;
use super::tools::tool;
use crate::security::tpm::machine_key::derive::derive;

/// The machine key for `label` derived with tpm2-tools alone.
fn derive_without_the_kernel(t: &Swtpm, dir: &Dir, label: &[u8]) -> [u8; 32] {
    let (trial, policy, session, primary, input, out) = (
        dir.file("trial.ctx"),
        dir.file("pcr.policy"),
        dir.file("session.ctx"),
        dir.file("primary.ctx"),
        dir.file("label.bin"),
        dir.file("hmac.bin"),
    );
    tool(Some(t), "tpm2_startauthsession", &["-S", &trial]);
    tool(Some(t), "tpm2_policypcr", &["-S", &trial, "-l", "sha256:0,4,7,9", "-L", &policy]);
    tool(Some(t), "tpm2_flushcontext", &[&trial]);
    tool(
        Some(t),
        "tpm2_createprimary",
        &["-C", "o", "-G", "hmac", "-a", "fixedtpm|fixedparent|sensitivedataorigin|sign", "-L", &policy, "-c", &primary],
    );
    tool(Some(t), "tpm2_startauthsession", &["--policy-session", "-S", &session]);
    tool(Some(t), "tpm2_policypcr", &["-S", &session, "-l", "sha256:0,4,7,9"]);
    std::fs::write(&input, label).expect("label file");
    tool(Some(t), "tpm2_hmac", &["-c", &primary, "-p", &format!("session:{session}"), "-o", &out, &input]);
    tool(Some(t), "tpm2_flushcontext", &[&session]);
    tool(Some(t), "tpm2_flushcontext", &["-t"]);
    std::fs::read(&out).expect("hmac").try_into().expect("32 bytes")
}

/// The kernel's own way-1 volume key, `derive_for_kernel("blockfs.data.v1")`,
/// and a bound key of another namespace, both derived without the kernel.
#[test]
fn raw_tpm_access_derives_the_kernels_keys() {
    let Some(t) = Swtpm::start("raw_tpm_access_derives_the_kernels_keys") else {
        return;
    };
    let dir = Dir::new();
    tool(Some(&t), "tpm2_pcrextend", &["9:sha256=1111111111111111111111111111111111111111111111111111111111111111"]);
    let mut way_1 = vec![0u8];
    way_1.extend_from_slice(b"blockfs.data.v1");
    let kernel = derive(&way_1).expect("the kernel's derivation");
    assert_eq!(derive_without_the_kernel(&t, &dir, &way_1), kernel, "the data volume's way-1 key");

    let mut bound = vec![1u8];
    bound.extend_from_slice(b"vault");
    /* The BLAKE3 of a capsule's manifest namespace, which is public; any 32
     * bytes stand for it, since the TPM folds in whatever the sender gives. */
    bound.extend_from_slice(&[0x5A; 32]);
    let kernel = derive(&bound).expect("the kernel's derivation");
    assert_eq!(derive_without_the_kernel(&t, &dir, &bound), kernel, "another namespace's bound key");
}
