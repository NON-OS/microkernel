// NONOS Operating System (AGPL-3.0-or-later)
//! A kernel the stage may place and enter, and say in the handoff was
//! checked: one whose signatures held (`kernel_check::signed`) and whose
//! self-attestation then held too. Its fields are private and `admit` is
//! its only maker, so nothing reaches the kernel placement or the
//! handoff `kernel_sig_ok` without both checks. Pure, so it is held on the
//! host (apple_stage1_proofs).

use crate::kernel_check::Signed;

#[derive(Debug)]
pub struct Admitted<'a> {
    kernel: &'a [u8],
    hash: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotAdmitted {
    /// The footer names no self-attestation proof.
    NoProof,
    /// The proof does not hold for this kernel.
    Attestation,
    /// The signed rollback index of the kernel is below the floor the stage was
    /// built with (docs/apple/rollback.md, option 1).
    BelowFloor { index: u32, floor: u32 },
}

impl<'a> Admitted<'a> {
    /// The ELF both signers signed and the proof attests.
    pub fn kernel(&self) -> &'a [u8] {
        self.kernel
    }

    /// BLAKE3 of `kernel`, the hash the signatures cover.
    pub fn hash(&self) -> &[u8; 32] {
        &self.hash
    }
}

/// `signed` admitted when its signed rollback index is at least `floor` and
/// `attests(kernel, proof)` holds of its proof: on the stage, the floor it
/// was built with and the loader self-attestation verifier. The floor is
/// checked first, so an older kernel is refused without its proof being
/// run.
pub fn admit<'a>(
    signed: Signed<'a>,
    floor: u32,
    attests: impl FnOnce(&[u8], &[u8]) -> bool,
) -> Result<Admitted<'a>, NotAdmitted> {
    if signed.rollback_index < floor {
        return Err(NotAdmitted::BelowFloor { index: signed.rollback_index, floor });
    }
    let proof = signed.proof.ok_or(NotAdmitted::NoProof)?;
    if !attests(signed.kernel, proof) {
        return Err(NotAdmitted::Attestation);
    }
    Ok(Admitted { kernel: signed.kernel, hash: signed.hash })
}
