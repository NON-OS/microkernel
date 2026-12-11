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

//! `--boot-object`: the release signature over an Apple boot object
//! (boot.bin), written alone to the output, in the bundle layout of the kernel,
//! over the message of the installer (nonos-install-mac/src/boot_object.rs,
//! mounted below). Both signatures are checked against the keys before the
//! file is written. The kernel inside the object keeps its own signatures
//! and rollback index; the object carries no index of its own.

use std::fs;

use anyhow::{bail, Context, Result};
use nonos_capsule_sign::algs::mldsa65::MlDsa65;
use nonos_capsule_sign::algs::traits::Verifier as PqVerifier;

use crate::args::Args;
use crate::{load_mldsa65_pub, release_signature_blob, sign_ed25519, sign_mldsa65};

#[path = "../../../../tools/nonos-install-mac/src/boot_object.rs"]
pub mod boot_object;

pub fn sign_boot_object(args: &Args) -> Result<()> {
    if args.rollback_index != 0 {
        bail!("a boot object carries no rollback index; its kernel's is signed into the kernel");
    }
    let object = fs::read(&args.input)
        .with_context(|| format!("Failed to read boot object: {}", args.input.display()))?;
    println!("Boot object: {} bytes", object.len());
    let message = boot_object::message(&object);
    let ed = sign_ed25519(args, &message)?;
    let pq_pub = load_mldsa65_pub(args)?;
    let pq_sig = sign_mldsa65(args, &message)?;
    let blob = release_signature_blob(ed.verifying_key.as_bytes(), &ed.sig, &pq_pub, &pq_sig);
    let sig = ed25519_dalek::Signature::from_bytes(&ed.sig);
    ed.verifying_key.verify_strict(&message, &sig).context("Ed25519 does not verify")?;
    if !MlDsa65::verify(&pq_pub, &message, &pq_sig).map_err(|e| anyhow::anyhow!("{}", e))? {
        bail!("ML-DSA-65 does not verify");
    }
    fs::write(&args.output, &blob)
        .with_context(|| format!("Failed to write {}", args.output.display()))?;
    println!("Wrote boot object signature: {} ({} bytes)", args.output.display(), blob.len());
    Ok(())
}
