// NONOS Operating System (AGPL-3.0-or-later)
//! What a release signs to vouch for an Apple boot object (boot.bin: the
//! first stage and the kernel it carries): this domain, the object length
//! and its SHA-256. One definition, mounted by path into the signer
//! (nonos-bootloader/tools/sign-kernel, `--boot-object`) and read here by
//! the installer, so the two cannot disagree; the domain keeps a kernel
//! signature from standing for those of a boot object.

use sha2::{Digest, Sha256};

pub const DOMAIN: &[u8] = b"NONOS:APPLE:BOOT-OBJECT:v1\0";

pub fn message(object: &[u8]) -> Vec<u8> {
    let mut m = DOMAIN.to_vec();
    m.extend_from_slice(&(object.len() as u64).to_le_bytes());
    m.extend_from_slice(&Sha256::digest(object));
    m
}
