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

//! The words of every refusal (src/display/boot/refusal), the real source,
//! and that none sends a person round in a circle.

#[path = "../../src/display/boot/refusal/advice.rs"]
pub mod advice;
#[path = "../../src/kernel_verify/fault.rs"]
mod fault;
#[path = "../../src/display/boot/refusal/kernel.rs"]
pub mod kernel;
#[path = "../../src/display/boot/refusal/platform.rs"]
pub mod platform;
#[path = "../../src/display/boot/refusal/policy.rs"]
pub mod policy;
#[path = "../../src/image_format/validate/error.rs"]
mod validate_error;

/// Under a saved Hardened policy the menu entry is not the cause, so the
/// remedy names what is: the four refusals of a machine short of Hardened.
#[test]
fn a_refusal_under_a_saved_policy_names_the_policy() {
    use advice::advice;
    let mut changed = 0;
    let tables = [&kernel::KERNEL[..], &platform::PLATFORM[..], &policy::POLICY[..]];
    for (reason, _) in tables.into_iter().flatten() {
        let (plain, saved) = (advice(reason, false), advice(reason, true));
        assert_eq!((plain.title, plain.what), (saved.title, saved.what));
        let has = |w: &[u8]| plain.remedy.windows(w.len()).any(|x| x == w);
        let circle = has(b"shows as ready") || has(b"Start Standard");
        assert_eq!(plain.remedy != saved.remedy, circle, "{}", String::from_utf8_lossy(reason));
        if circle {
            changed += 1;
            let words = String::from_utf8_lossy(saved.remedy).into_owned();
            let way = ["press K in the boot menu to change", "Press K in the boot menu and save"];
            assert!(way.iter().any(|w| words.contains(w)), "{words}");
        }
    }
    assert_eq!(changed, 7);
}

/// The words the floor check stops with are the ones the advice is found by.
#[test]
fn a_missing_floor_is_named_and_not_reported_as_unknown() {
    let site = include_str!("../../src/boot/crypto/rollback/floor.rs");
    assert!(site.contains("show_error_screen(why.stop.as_bytes());"));
    let why = crate::security::anti_rollback::TpmFloor::NotStarted.words(None);
    let a = advice::advice(why.stop.as_bytes(), false);
    assert_eq!(a.title, b"No rollback floor in the TPM");
    assert!(a.remedy.starts_with(b"Start Standard once."));
}

/// A kernel whose trailer holds no STARK is refused for the
/// proof, in every mode, and never reported as unsigned.
#[test]
fn a_trailer_without_a_stark_is_named_for_the_proof() {
    use crate::image_format::parse::ParseError;
    use validate_error::ImageValidationError::*;
    assert!(ProofMagicInvalid.lacks_stark() && ProofRequired.lacks_stark());
    for other in [KernelTooSmall, KernelNotElf, SignatureSizeMismatch, SignatureAllZeros] {
        assert!(!other.lacks_stark(), "{other:?}");
    }
    assert!(!HashAlgorithmMismatch.lacks_stark() && !SignatureAlgorithmMismatch.lacks_stark());
    assert!(!ParseError(ParseError::FooterMagicInvalid).lacks_stark());
    let verify = include_str!("../../src/kernel_verify/verify.rs");
    assert!(verify.contains("result.lacks_stark = e.lacks_stark();"));
    let gate = include_str!("../../src/boot/crypto/signature/verify.rs");
    assert!(gate.contains("Some(KernelFault::NoStark) => handle_no_stark(st, gop),"));
    let error = include_str!("../../src/boot/crypto/signature/error.rs");
    let body = error.split("pub fn handle_no_stark(").nth(1).expect("no handler");
    let body = &body[..body.find("\n}").unwrap()];
    assert!(!body.contains("mode") && !body.contains("if !"), "a mode lets it on");
    assert!(body.contains("show_error_screen(b\"kernel attestation required\");"));
    assert!(body.contains("fatal_reset("));
    let a = advice::advice(b"kernel attestation required", false);
    assert_eq!(a.title, b"The kernel has no STARK attestation");
}

/// A kernel with no trailer at all is a kernel nobody signed, and says so. A
/// trailer without a STARK is named first, whatever else is wrong with it.
#[test]
fn a_kernel_with_no_trailer_still_says_it_is_not_signed() {
    use crate::image_format::footer::FOOTER_MAGIC;
    use crate::image_format::parse::has_production_footer;
    use fault::{first_fault, KernelFault};
    let mut bare = vec![0u8; 4096];
    bare[..4].copy_from_slice(b"\x7fELF");
    assert!(!has_production_footer(&bare) && !has_production_footer(&bare[..8]));
    let at = bare.len() - crate::image_format::footer::FOOTER_SIZE;
    bare[at..at + 8].copy_from_slice(&FOOTER_MAGIC);
    assert!(has_production_footer(&bare), "the footer is what is missing above");
    let missing = include_str!("../../src/kernel_verify/footer.rs");
    assert!(missing.contains("result.signature_present = false;"));
    assert!(!missing.contains("lacks_stark"), "no trailer is not a trailer without a STARK");

    assert_eq!(first_fault(false, false, false, false), Some(KernelFault::NotSigned));
    let gate = include_str!("../../src/boot/crypto/signature/verify.rs");
    assert!(gate.contains("Some(KernelFault::NotSigned) => handle_no_signature(st, mode, gop),"));
    let a = advice::advice(b"Kernel not signed", false);
    assert_eq!(a.title, b"The kernel is not signed");

    for bits in 0..16u8 {
        let [lacks, signed, valid, proven] = [1, 2, 4, 8].map(|b| bits & b != 0);
        let fault = first_fault(lacks, signed, valid, proven);
        assert_eq!(fault == Some(KernelFault::NoStark), lacks, "{bits:04b}");
        assert_eq!(fault.is_none(), !lacks && signed && valid && proven, "{bits:04b}");
    }
}

/// Too little memory for the system is said as that, with the line the
/// loader gives (src/entry/room.rs), and not as a boot that stopped for a
/// reason it did not know.
#[test]
fn too_little_memory_is_named_with_what_to_give_the_machine() {
    let a = advice::advice(b"Too little memory: 1088 MiB here, 1961 MiB needed", false);
    assert_eq!(a.title, b"This machine has too little memory");
    let what = String::from_utf8_lossy(a.what).into_owned();
    assert!(what.contains("how much memory this machine has and the least"), "{what}");
    assert_eq!(
        a.remedy,
        b"Give the machine at least that much memory, or start N\xD8NOS on one that has it."
    );
    assert_eq!(advice::advice(b"Kernel not read", false).title, b"The kernel could not be read");
}
