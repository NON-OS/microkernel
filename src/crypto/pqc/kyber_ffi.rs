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

//! The PQClean ML-KEM entry points for the parameter set the build picks,
//! behind three wrappers with fixed buffer sizes.

/// Binds the three PQClean calls named by `$kp`, `$enc`, `$dec` and wraps
/// them. The contract of each wrapper is that of the C: every pointer is valid for the
/// size the parameter set names (kyber.rs), and output buffers do not
/// overlap inputs.
macro_rules! mlkem {
    ($kp:ident, $enc:ident, $dec:ident) => {
        extern "C" {
            fn $kp(pk: *mut u8, sk: *mut u8) -> i32;
            fn $enc(ct: *mut u8, ss: *mut u8, pk: *const u8) -> i32;
            fn $dec(ss: *mut u8, ct: *const u8, sk: *const u8) -> i32;
        }

        /// # Safety
        /// `pk` and `sk` writable for PUBLICKEY_BYTES and SECRETKEY_BYTES.
        pub(super) unsafe fn keypair(pk: *mut u8, sk: *mut u8) -> i32 {
            // SAFETY: the C writes exactly PUBLICKEY_BYTES to `pk` and
            // SECRETKEY_BYTES to `sk`, the sizes this fn caller vouches
            // for, and keeps neither pointer past the call.
            unsafe { $kp(pk, sk) }
        }

        /// # Safety
        /// `ct` and `ss` writable for CIPHERTEXT_BYTES and SHAREDSECRET_BYTES,
        /// `pk` readable for PUBLICKEY_BYTES.
        pub(super) unsafe fn encaps(ct: *mut u8, ss: *mut u8, pk: *const u8) -> i32 {
            // SAFETY: the C reads PUBLICKEY_BYTES from `pk` and writes
            // CIPHERTEXT_BYTES to `ct` and SHAREDSECRET_BYTES to `ss`, the
            // sizes the caller vouches of this fn for; it keeps no pointer.
            unsafe { $enc(ct, ss, pk) }
        }

        /// # Safety
        /// `ss` writable for SHAREDSECRET_BYTES, `ct` and `sk` readable for
        /// CIPHERTEXT_BYTES and SECRETKEY_BYTES.
        pub(super) unsafe fn decaps(ss: *mut u8, ct: *const u8, sk: *const u8) -> i32 {
            // SAFETY: the C reads CIPHERTEXT_BYTES from `ct` and
            // SECRETKEY_BYTES from `sk` and writes SHAREDSECRET_BYTES to
            // `ss`, the sizes the caller vouches of this fn for; it keeps no
            // pointer.
            unsafe { $dec(ss, ct, sk) }
        }
    };
}

#[cfg(all(not(feature = "mlkem512"), not(feature = "mlkem1024")))]
mlkem!(
    PQCLEAN_MLKEM768_CLEAN_crypto_kem_keypair,
    PQCLEAN_MLKEM768_CLEAN_crypto_kem_enc,
    PQCLEAN_MLKEM768_CLEAN_crypto_kem_dec
);

#[cfg(feature = "mlkem512")]
mlkem!(
    PQCLEAN_MLKEM512_CLEAN_crypto_kem_keypair,
    PQCLEAN_MLKEM512_CLEAN_crypto_kem_enc,
    PQCLEAN_MLKEM512_CLEAN_crypto_kem_dec
);

#[cfg(feature = "mlkem1024")]
mlkem!(
    PQCLEAN_MLKEM1024_CLEAN_crypto_kem_keypair,
    PQCLEAN_MLKEM1024_CLEAN_crypto_kem_enc,
    PQCLEAN_MLKEM1024_CLEAN_crypto_kem_dec
);
