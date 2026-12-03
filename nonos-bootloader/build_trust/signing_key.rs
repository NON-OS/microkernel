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

fn resolve_signing_key_path() -> String {
    match env::var("NONOS_SIGNING_KEY") {
        Ok(path) if !path.trim().is_empty() => {
            if production_mode() && !Path::new(&path).exists() {
                panic!("production bootloader requires NONOS_SIGNING_KEY to point at an existing release key");
            }
            path
        }
        _ if production_mode() => {
            panic!("production bootloader requires NONOS_SIGNING_KEY and must not generate a signing key");
        }
        _ => resolve_development_signing_key(),
    }
}

// A development build may use the seed left at keys/signing_key_v1.bin, but
// the build never writes one: a key in the source tree is one commit away
// from being published. Without a seed it stops and says what to set.
fn resolve_development_signing_key() -> String {
    let default = "keys/signing_key_v1.bin";
    if Path::new(default).exists() {
        return String::from(default);
    }
    panic!(
        "no kernel signing key: set NONOS_SIGNING_KEY to a 32-byte Ed25519 seed, or \
         NONOS_TRUST_ANCHOR_PUBKEY to its 32-byte public key, with NONOS_MLDSA65_PUBKEY and \
         NONOS_KERNEL_ATTEST_ROOT as well. The build writes no key into the source tree; make \
         a throwaway seed outside it, as `head -c 32 /dev/urandom > /tmp/nonos-dev.seed`, or \
         build through make, which passes its own."
    );
}

fn derive_ed25519_public_key(seed: &[u8; 32]) -> [u8; 32] {
    compute_ed25519_pubkey(seed)
}

fn compute_ed25519_pubkey(scalar: &[u8; 32]) -> [u8; 32] {
    use ed25519_dalek::SigningKey;
    let signing_key = SigningKey::from_bytes(scalar);
    signing_key.verifying_key().to_bytes()
}

fn compute_key_id(public_key: &[u8; 32]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_derive_key("NONOS:KEYID:ED25519:v1");
    hasher.update(public_key);
    *hasher.finalize().as_bytes()
}
