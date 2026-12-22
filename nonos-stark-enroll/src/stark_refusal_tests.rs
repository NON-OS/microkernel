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

//! One real format 8 proof of a kernel slot, made by this tool, and the
//! verifier the loader runs (nox_verify through nonos-proof-verify): it is
//! accepted as made, and refused for a flipped proof byte, for a public word
//! that is not the one proved, and for a proof whose header names another
//! format. What is proved is that the kernel's context digest sits at that
//! slot of the enrolled root; the path and the publics are in the clear.

use nonos_attest_path::{encode_v4, parse_v4, root_words, Kind, MAX_PROOF_V4};
use nonos_proof_verify::{check_v4, statement_kind, Refused};
use nox_verify::gate::{format_of, verify_attestation, Format, Refusal};

use crate::context::kernel_context;
use crate::policy::{enroll, Slot};

struct Made {
    root: [u8; 32],
    ctx: Vec<u8>,
    path: Vec<u8>,
    proof: Vec<u8>,
}

/// The proof, made once for every test here: proving is the slow part.
fn made() -> &'static Made {
    static MADE: std::sync::OnceLock<Made> = std::sync::OnceLock::new();
    MADE.get_or_init(make)
}

fn make() -> Made {
    crate::derive::set_for_selftest([21; 32]);
    let image = *blake3::hash(b"kernel image under test").as_bytes();
    let p = enroll(&[Slot::Kernel(image)], &[22; 32]).expect("enrolment");
    let v = parse_v4(&p.trailers[0], Kind::Kernel, MAX_PROOF_V4).expect("a v4 trailer");
    let (path, proof) = (v.path.to_vec(), v.proof.to_vec());
    Made { root: p.root, ctx: kernel_context(&image), path, proof }
}

fn publics(m: &Made) -> [u64; 9] {
    let kind = statement_kind(Kind::Kernel).expect("a proved kind");
    nox_verify::attest::words(root_words(&m.root).expect("canonical"), &m.ctx, kind).expect("words")
}

fn gate(m: &Made, proof: &[u8]) -> Result<(), Refused> {
    let t = encode_v4(Kind::Kernel, &m.path, proof).expect("a trailer");
    check_v4(&m.root, Kind::Kernel, &m.ctx, &t, false).map(drop)
}

#[test]
fn a_real_kernel_proof_is_format_8_and_accepted() {
    let m = made();
    assert_eq!(format_of(&m.proof), Some(Format::Eight));
    let started = std::time::Instant::now();
    assert_eq!(gate(&m, &m.proof), Ok(()));
    eprintln!("format 8 kernel slot verify: {} ms", started.elapsed().as_millis());
    assert_eq!(verify_attestation(Format::Eight, &m.proof, &publics(&m)), Ok(()));
}

#[test]
fn a_flipped_proof_byte_is_refused() {
    let m = made();
    for at in [5, m.proof.len() / 3, m.proof.len() / 2, m.proof.len() - 1] {
        let mut bad = m.proof.clone();
        bad[at] ^= 0x01;
        assert!(matches!(gate(&m, &bad), Err(Refused::Stark8(_))), "byte {at}");
    }
}

#[test]
fn a_public_word_that_was_not_proved_is_refused() {
    let m = made();
    for i in 0..9 {
        let mut words = publics(&m);
        words[i] ^= 1;
        assert!(verify_attestation(Format::Eight, &m.proof, &words).is_err(), "word {i}");
    }
    let other = kernel_context(&[9; 32]);
    let t = encode_v4(Kind::Kernel, &m.path, &m.proof).expect("a trailer");
    assert_eq!(check_v4(&m.root, Kind::Kernel, &other, &t, false), Err(Refused::Path));
}

#[test]
fn a_proof_naming_another_format_is_refused() {
    let m = made();
    let mut seven = m.proof.clone();
    seven[3..5].copy_from_slice(&[b'P', 7]);
    assert_eq!(format_of(&seven), Some(Format::Seven));
    assert_eq!(verify_attestation(Format::Eight, &seven, &publics(&m)), Err(Refusal::Format));
    assert!(matches!(gate(&m, &seven), Err(Refused::Stark(..))));
    let mut none = m.proof.clone();
    none[0] = b'Z';
    assert_eq!(format_of(&none), None);
    assert_eq!(verify_attestation(Format::Eight, &none, &publics(&m)), Err(Refusal::Format));
    assert!(gate(&m, &none).is_err());
}
