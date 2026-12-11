// NONOS Operating System (AGPL-3.0-or-later)
//! Development builds only (the `dev-trust` feature): `--dev-trust <dir>`
//! checks boot.bin against scratch keys, so a stage built with them (the
//! the A1 runs of lab) installs. The directory holds `ed25519.pub` (32 bytes) or
//! the scratch `ed25519.seed`, and `mldsa65.pub` in the key tools' envelope. Every run of such a build
//! says so in red. A release build has no such flag (main.rs) and trusts the
//! release keys alone.

use crate::verify::Trust;

pub const BANNER: &str =
    "\x1b[41;97m DEVELOPMENT BUILD: boot.bin can be checked against scratch keys (--dev-trust); never use this build on a machine you rely on \x1b[0m";

fn ed25519_id(public: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new_derive_key("NONOS:KEYID:ED25519:v1");
    h.update(public);
    *h.finalize().as_bytes()
}

/// An ML-DSA-65 public key file as the key tools write it (`NONOSPK1`,
/// algorithm 3, a big-endian length of 1952, the key), the envelope the
/// the build of stage reads (nonos-bootloader/build_trust/public_key.rs).
fn mldsa65_public(data: &[u8]) -> Option<[u8; nonos_mldsa65::PUBLIC_LEN]> {
    let ok = data.len() == 11 + nonos_mldsa65::PUBLIC_LEN
        && data[..8] == *b"NONOSPK1"
        && data[8] == 0x03
        && u16::from_be_bytes([data[9], data[10]]) as usize == nonos_mldsa65::PUBLIC_LEN;
    ok.then(|| data[11..].try_into().ok()).flatten()
}

/// The scratch keys in `dir`, or why not.
pub fn load(dir: &str) -> Result<Trust, String> {
    let read = |name: &str| std::fs::read(std::path::Path::new(dir).join(name));
    let ed25519: [u8; 32] = match (read("ed25519.pub"), read("ed25519.seed")) {
        (Ok(p), _) => p.try_into().map_err(|_| "ed25519.pub is not 32 bytes")?,
        (_, Ok(s)) => {
            let seed: [u8; 32] = s.try_into().map_err(|_| "ed25519.seed is not 32 bytes")?;
            ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key().to_bytes()
        }
        _ => return Err(format!("no ed25519.pub or ed25519.seed in {dir}")),
    };
    let pq = read("mldsa65.pub").map_err(|_| format!("no mldsa65.pub in {dir}"))?;
    let mldsa65 = mldsa65_public(&pq).ok_or("mldsa65.pub is not an ML-DSA-65 public key")?;
    Ok(Trust {
        ed25519,
        ed25519_id: ed25519_id(&ed25519),
        mldsa65: Box::new(mldsa65),
        source: format!("SCRATCH keys from {dir} (development build)"),
    })
}
