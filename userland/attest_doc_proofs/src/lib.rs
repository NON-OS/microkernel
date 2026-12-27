// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for what the Proofs window says about a boot: the rules that
//! decide each line, the check of the document the TPM signs, and the records
//! the kernel hands over, each held to its reader. Every file under test is
//! compiled from the source that ships.

extern crate alloc;

/// A TPM the proofs hold, which signs whole documents.
pub mod tpm;

/// The judged half of the window (capsule_about/src/about/data/proofs), laid
/// out as it is there.
#[cfg(test)]
mod proofs;

#[cfg(test)]
mod answers_tests;
#[cfg(test)]
mod boots;
#[cfg(test)]
mod census_tests;
#[cfg(test)]
mod chain_tests;
#[cfg(test)]
mod check_tests;
#[cfg(test)]
mod document_tests;
#[cfg(test)]
mod evidence_tests;
#[cfg(test)]
mod green_tests;
#[cfg(test)]
mod keys_tests;
#[cfg(test)]
mod machine_tests;
#[cfg(test)]
mod programs_tests;
#[cfg(test)]
mod proof_format_tests;
#[cfg(test)]
mod share_tests;
#[cfg(test)]
mod signed_tests;
#[cfg(test)]
mod truth;
#[cfg(test)]
mod truth_tests;
#[cfg(test)]
mod verdict_tests;

/// The words the System section and the boot splash share.
#[cfg(test)]
#[path = "../../capsule_about/src/about/data/dma_words.rs"]
pub mod dma_words;

/// The pid 0 firmware entry of the registry: listed apart, never a program.
#[cfg(test)]
mod firmware_tests;

#[cfg(test)]
#[path = "../../../src/security/attest_policy/record.rs"]
mod kernel_policy_record;

#[cfg(test)]
#[path = "../../libc/src/attest_policy.rs"]
mod libc_policy_record;

#[cfg(test)]
mod policy_record_tests;

/// The kernel's `MkBootAttest` encoder and libc's reader, unchanged, held to
/// each other the same way.
#[cfg(test)]
#[path = "../../../src/security/boot/loader_check/record.rs"]
mod kernel_boot_record;

#[cfg(test)]
#[path = "../../libc/src/boot_attest/record.rs"]
mod libc_boot_record;

#[cfg(test)]
mod boot_record_tests;

/// The verdict of the loader and what the kernel makes of it, for the row of
/// the Proofs window.
#[cfg(test)]
#[path = "../../../nonos-bootloader/src/kernel_verify/proof.rs"]
pub mod loader_proof;
#[cfg(test)]
#[path = "../../../src/boot/handoff/types/proof_said.rs"]
pub mod proof_said;
