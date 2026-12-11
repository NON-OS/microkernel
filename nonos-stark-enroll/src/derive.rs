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

//! The only secret randomness of the enrollment, derived rather than drawn. The
//! policy tree pad seed and each proof 64 bytes of blinding come from
//! keyed BLAKE3, a PRF under the enroll key, over everything the value
//! depends on, each use under its own domain tag. One commit, one key set
//! and one list of inputs then give one root, one set of trailers and one
//! image. The blinding stays hidden from anyone without the key, which is
//! what zero knowledge asks of it; the key is used for nothing else.

use std::sync::OnceLock;

use crate::io::die;

pub const PAD_TAG: &str = "nonos/enroll/pad_seed/v1";
pub const BLIND_TAG: &str = "nonos/enroll/blind/v1";

/// The path of the key when NONOS_ENROLL_KEY names none: beside the signing keys.
const DEFAULT_PATH: &str = ".keys/enroll_key.bin";

pub struct EnrollKey([u8; 32]);

static KEY: OnceLock<EnrollKey> = OnceLock::new();

impl EnrollKey {
    pub const fn from_bytes(key: [u8; 32]) -> Self {
        EnrollKey(key)
    }

    /// 32 bytes for `tag` over `parts`. Every part is length-prefixed, so no
    /// two lists of parts hash alike.
    pub fn prf(&self, tag: &str, parts: &[&[u8]]) -> [u8; 32] {
        let mut h = blake3::Hasher::new_keyed(&self.0);
        for p in core::iter::once(tag.as_bytes()).chain(parts.iter().copied()) {
            h.update(&(p.len() as u64).to_le_bytes());
            h.update(p);
        }
        *h.finalize().as_bytes()
    }

    /// The 64 bytes of blinding for one proof attempt: the statement (root,
    /// kind, context), the witness (the slot path), and the prover format
    /// and point, so a later prover never takes the blinding of an earlier one for
    /// an equal witness.
    pub fn blinding(
        &self,
        format: &[u8],
        root: &[u8; 32],
        kind: u8,
        ctx: &[u8],
        path: &[u8],
        attempt: u8,
    ) -> [u8; 64] {
        let half = |i: u8| self.prf(BLIND_TAG, &[format, root, &[kind], ctx, path, &[attempt, i]]);
        let mut out = [0u8; 64];
        out[..32].copy_from_slice(&half(0));
        out[32..].copy_from_slice(&half(1));
        out
    }
}

/// The key of the run: set once by the self-test, else read from NONOS_ENROLL_KEY
/// or `.keys/enroll_key.bin`, exactly 32 bytes and readable by its owner
/// alone; anything else stops the run.
pub fn key() -> &'static EnrollKey {
    KEY.get_or_init(|| {
        let path = std::env::var("NONOS_ENROLL_KEY").unwrap_or_else(|_| DEFAULT_PATH.to_owned());
        refuse_shared(&path);
        match std::fs::read(&path) {
            Ok(b) => match <[u8; 32]>::try_from(b.as_slice()) {
                Ok(k) if k == [0; 32] => die(&format!("{path}: an all-zero enroll key")),
                Ok(k) => EnrollKey(k),
                Err(_) => die(&format!("{path}: {} bytes; the enroll key is 32", b.len())),
            },
            Err(e) => die(&format!(
                "{path}: {e}; enrollment needs its 32-byte enroll key \
                 (NONOS_ENROLL_KEY, or nonos-ci/setup-signing-key.sh for a scratch one)"
            )),
        }
    })
}

/// A key file group or others can read has been exposed to them, and every
/// blinding made under it with it; that is refused, never warned past.
#[cfg(unix)]
fn refuse_shared(path: &str) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = std::fs::metadata(path) {
        let mode = m.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            die(&format!("{path}: mode {mode:o}; the enroll key must be 600 (chmod 600 {path})"));
        }
    }
}

#[cfg(not(unix))]
fn refuse_shared(_: &str) {}

/// The key of the self-test, before anything reads one.
pub fn set_for_selftest(key: [u8; 32]) {
    let _ = KEY.set(EnrollKey(key));
}

/// The pad seed for a tree of `slots`' contexts, in order.
pub fn pad_seed(contexts: &[(u8, Vec<u8>)]) -> [u8; 32] {
    let parts: Vec<Vec<u8>> = contexts.iter().map(|(k, c)| [&[*k][..], c].concat()).collect();
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    key().prf(PAD_TAG, &refs)
}
