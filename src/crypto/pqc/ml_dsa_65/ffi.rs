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

//! The PQClean ML-DSA entry points for the parameter set the build picks,
//! behind three wrappers. Sizes are those of constants.rs.

/// Binds the three PQClean calls named by `$kp`, `$sign`, `$verify` and
/// wraps them. The contract of each wrapper is that of the C: every pointer is valid
/// for the length named beside it, and outputs do not overlap inputs.
macro_rules! mldsa {
    ($kp:ident, $sign:ident, $verify:ident) => {
        extern "C" {
            fn $kp(pk: *mut u8, sk: *mut u8) -> i32;
            fn $sign(sig: *mut u8, siglen: *mut usize, m: *const u8, mlen: usize, sk: *const u8)
                -> i32;
            fn $verify(sig: *const u8, siglen: usize, m: *const u8, mlen: usize, pk: *const u8)
                -> i32;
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
        /// `sig` writable for SIGNATURE_BYTES, `siglen` a writable usize,
        /// `m` readable for `mlen` and `sk` for SECRETKEY_BYTES.
        pub(super) unsafe fn sign(
            sig: *mut u8,
            siglen: *mut usize,
            m: *const u8,
            mlen: usize,
            sk: *const u8,
        ) -> i32 {
            // SAFETY: the C reads `mlen` bytes of `m` and SECRETKEY_BYTES of
            // `sk`, writes at most SIGNATURE_BYTES to `sig` and its length
            // to `siglen`: the extents the caller vouches of this fn for. It
            // keeps no pointer.
            unsafe { $sign(sig, siglen, m, mlen, sk) }
        }

        /// # Safety
        /// `sig` readable for `siglen`, `m` for `mlen`, `pk` for
        /// PUBLICKEY_BYTES.
        pub(super) unsafe fn verify(
            sig: *const u8,
            siglen: usize,
            m: *const u8,
            mlen: usize,
            pk: *const u8,
        ) -> i32 {
            // SAFETY: the C only reads: `siglen` bytes of `sig`, `mlen` of
            // `m` and PUBLICKEY_BYTES of `pk`, the extents this fn caller
            // vouches for. It keeps no pointer.
            unsafe { $verify(sig, siglen, m, mlen, pk) }
        }
    };
}

#[cfg(all(feature = "mldsa2", not(feature = "mldsa3"), not(feature = "mldsa5")))]
mldsa!(
    PQCLEAN_MLDSA44_CLEAN_crypto_sign_keypair,
    PQCLEAN_MLDSA44_CLEAN_crypto_sign_signature,
    PQCLEAN_MLDSA44_CLEAN_crypto_sign_verify
);

#[cfg(any(
    all(feature = "mldsa3", not(feature = "mldsa2"), not(feature = "mldsa5")),
    all(not(feature = "mldsa2"), not(feature = "mldsa3"), not(feature = "mldsa5"))
))]
mldsa!(
    PQCLEAN_MLDSA65_CLEAN_crypto_sign_keypair,
    PQCLEAN_MLDSA65_CLEAN_crypto_sign_signature,
    PQCLEAN_MLDSA65_CLEAN_crypto_sign_verify
);

#[cfg(all(feature = "mldsa5", not(feature = "mldsa2"), not(feature = "mldsa3")))]
mldsa!(
    PQCLEAN_MLDSA87_CLEAN_crypto_sign_keypair,
    PQCLEAN_MLDSA87_CLEAN_crypto_sign_signature,
    PQCLEAN_MLDSA87_CLEAN_crypto_sign_verify
);
