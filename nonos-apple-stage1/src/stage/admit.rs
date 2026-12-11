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

//! Admitting the carried kernel: both signatures over it, then its
//! self-attestation against the enrolled root and the rollback floor.

use super::report::{show, stop};
use super::stop::Stop;
use crate::admitted::{self, Admitted, NotAdmitted};
use crate::fbcon::Console;
use crate::kernel_check::{self, Anchors, Refused};

/// Check the kernel as the loader does, signatures first, then its
/// self-attestation, and stop at the first refusal. The checks run with
/// caching on: The lock of ML-DSA is an exclusive load and store, which Device
/// memory does not promise to keep.
pub(super) fn admit<'a>(con: &mut Option<Console>, image: &'a [u8]) -> Admitted<'a> {
    let trust = Anchors {
        ed25519: &crate::trust::NONOS_PUBLIC_KEY,
        ed25519_id: &crate::trust::NONOS_KEY_ID,
        mldsa65: &crate::trust::NONOS_MLDSA65_PUBLIC_KEY,
    };
    if let Some(c) = con {
        c.write(b"kernel carried, ");
        c.dec(image.len() as u64);
        c.write(b" bytes; checking it\n");
    }
    show(con);
    let signed = match kernel_check::signed(image, &trust) {
        Ok(s) => s,
        Err(Refused::Image(_)) => stop(con, Stop::KernelImage),
        Err(Refused::Signer) => stop(con, Stop::KernelSigner),
        Err(Refused::Signature { .. }) => stop(con, Stop::KernelSignature),
    };
    if let Some(c) = con {
        c.write(b"signed by both trusted keys, rollback index ");
        c.dec(u64::from(signed.rollback_index));
        c.write(b" (floor ");
        c.dec(u64::from(crate::floor::ROLLBACK_FLOOR));
        c.write(b"), BLAKE3 ");
        let mut text = [0u8; 16];
        for (i, b) in signed.hash[..8].iter().enumerate() {
            text[2 * i] = b"0123456789abcdef"[usize::from(b >> 4)];
            text[2 * i + 1] = b"0123456789abcdef"[usize::from(b & 0xf)];
        }
        c.write(&text);
        c.write(b"...\n");
    }
    show(con);
    #[cfg(feature = "semihosting")]
    let rollback_index = signed.rollback_index;
    let admitted = match admitted::admit(
        signed,
        crate::floor::ROLLBACK_FLOOR,
        crate::self_attest::verify_kernel_self_attestation,
    ) {
        Ok(a) => a,
        Err(NotAdmitted::NoProof) => stop(con, Stop::KernelNoProof),
        Err(NotAdmitted::Attestation) => stop(con, Stop::KernelAttestation),
        Err(NotAdmitted::BelowFloor { .. }) => stop(con, Stop::KernelBelowFloor),
    };
    if let Some(c) = con {
        c.write(b"self-attestation holds; arena peak ");
        c.dec(crate::allocator::peak() as u64 >> 10);
        c.write(b" KiB, stack ");
        c.dec(super::cores::stack_used() as u64 >> 10);
        c.write(b" KiB\n");
    }
    #[cfg(feature = "semihosting")]
    crate::semihosting::dump(b"stage1-kernel-check.bin\0", &{
        let mut out = [0u8; 48];
        out[..32].copy_from_slice(admitted.hash());
        out[32..36].copy_from_slice(&rollback_index.to_le_bytes());
        out[36..40].copy_from_slice(&(crate::allocator::peak() as u32).to_le_bytes());
        out[40..44].copy_from_slice(&(super::cores::stack_used() as u32).to_le_bytes());
        out
    });
    admitted
}
