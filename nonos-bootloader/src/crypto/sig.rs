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

extern crate alloc;

pub use super::keys::{
    derive_keyid, get_build_timestamp, get_key_fingerprint, get_nonos_key, get_nonos_key_id,
    init_nonos_keys, init_production_keys, is_initialized, key_count, KeyId, KeyStore, KEYSTORE,
    MAX_KEYS, NONOS_SIGNING_KEY, PK_LEN,
};

pub use super::verifier::{perform_crypto_health_check, SignatureVerifier};
pub use super::verify::{
    verify_signature, verify_signature_bytes, verify_signature_full, CapsuleMetadata,
    CertificateStatus, SignatureStatus, VerifyError, SIG_LEN,
};

pub fn wipe_signing_state() {
    let mut store = KEYSTORE.lock();
    for key in store.keys.iter_mut() {
        crate::security::memory::zeroize_32(key);
    }
    store.count = 0;
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
