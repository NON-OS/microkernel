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

/// `signed` admitted when `attests(kernel, proof)` holds of its proof: on
/// the stage, the loader self-attestation verifier.
pub fn admit<'a>(
    signed: Signed<'a>,
    attests: impl FnOnce(&[u8], &[u8]) -> bool,
) -> Result<Admitted<'a>, NotAdmitted> {
    let proof = signed.proof.ok_or(NotAdmitted::NoProof)?;
    if !attests(signed.kernel, proof) {
        return Err(NotAdmitted::Attestation);
    }
    Ok(Admitted { kernel: signed.kernel, hash: signed.hash })
}
