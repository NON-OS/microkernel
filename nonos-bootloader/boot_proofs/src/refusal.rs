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
        let circle = has(b"ready") || has(b"Start Standard");
        assert_eq!(plain.remedy != saved.remedy, circle, "{}", String::from_utf8_lossy(reason));
        if circle {
            changed += 1;
            let words = String::from_utf8_lossy(saved.remedy).into_owned();
            let way = ["press K in the boot menu to change", "Press K in the boot menu and save"];
            assert!(way.iter().any(|w| words.contains(w)), "{words}");
        }
    }
    assert_eq!(changed, 6);
}

/// The words the floor check stops with are the ones the advice is found by.
#[test]
fn a_missing_floor_is_named_and_not_reported_as_unknown() {
    let site = include_str!("../../src/boot/crypto/rollback/floor.rs");
    assert!(site.contains("\"{} needs a TPM: its rollback floor"));
    for mode in ["Hardened", "Air-Gapped"] {
        let a = advice::advice(format!("{mode} needs a TPM: its rollback floor").as_bytes(), false);
        assert_eq!(a.title, b"No rollback floor in the TPM");
        assert!(a.remedy.starts_with(b"Start Standard once."));
    }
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
    let first = "    if res.lacks_stark {\n        handle_no_stark(st, gop);\n    } else if";
    assert!(gate.contains(first), "asked before the signature");
    let error = include_str!("../../src/boot/crypto/signature/error.rs");
    let body = error.split("pub fn handle_no_stark(").nth(1).expect("no handler");
    let body = &body[..body.find("\n}").unwrap()];
    assert!(!body.contains("mode") && !body.contains("if !"), "a mode lets it on");
    assert!(body.contains("show_error_screen(b\"kernel attestation required\");"));
    assert!(body.contains("fatal_reset("));
    let a = advice::advice(b"kernel attestation required", false);
    assert_eq!(a.title, b"The kernel has no STARK attestation");
}
