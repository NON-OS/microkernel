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

//! What the tool writes, read by the carry of the stage and kernel checks,
//! and the objects they refuse.

#[path = "support/fixture.rs"]
mod fixture;

use fixture::{stage_elf, Keys, Trailer};
use nonos_apple_boot_object::admitted::NotAdmitted;
use nonos_apple_boot_object::carry::{self, CarryError, HEADER_LEN, MAGIC};
use nonos_apple_boot_object::kernel_check::Refused;
use nonos_apple_boot_object::{check, compose, elf_symbol, Carried, Refusal};

const IMAGE_END: u64 = 0x2_0000;
static RAW: [u8; 0x1_8000] = [0x11; 0x1_8000];

#[test]
fn the_stage_reads_what_compose_writes() {
    let keys = Keys::new(7);
    let kernel = keys.kernel(9, Trailer::Enrolled);
    let object = compose(&RAW, IMAGE_END, &kernel, &keys.trust(9)).unwrap();
    let at = IMAGE_END as usize;
    assert_eq!(&object[..RAW.len()], &RAW[..]);
    assert!(object[RAW.len()..at].iter().all(|&b| b == 0));
    let header: &[u8; 16] = object[at..at + 16].try_into().unwrap();
    assert_eq!(header[..8], MAGIC);
    let found = carry::find(IMAGE_END, header, object.len() as u64).unwrap();
    let image = carry::Carried::Image { at: IMAGE_END + HEADER_LEN, len: kernel.len() as u64 };
    assert_eq!(found, image);
    assert_eq!(&object[at + 16..], &kernel[..]);
    let carried = check(&object, IMAGE_END, &keys.trust(9)).unwrap();
    assert_eq!(carried, Carried { len: kernel.len() as u64, rollback_index: 9 });
}

#[test]
fn a_truncated_carry_is_refused() {
    let keys = Keys::new(7);
    let object =
        compose(&RAW, IMAGE_END, &keys.kernel(3, Trailer::Enrolled), &keys.trust(0)).unwrap();
    for cut in [1, 64, object.len() - IMAGE_END as usize - 17] {
        let short = &object[..object.len() - cut];
        let got = check(short, IMAGE_END, &keys.trust(0));
        assert_eq!(got, Err(Refusal::Carry(CarryError::PastLoaded)), "cut {cut}");
    }
    let headless = &object[..IMAGE_END as usize + 8];
    assert_eq!(check(headless, IMAGE_END, &keys.trust(0)), Err(Refusal::NoHeader));
    let mut longer = object.clone();
    longer.push(0);
    assert_eq!(check(&longer, IMAGE_END, &keys.trust(0)), Err(Refusal::TrailingBytes));
}

#[test]
fn a_mis_signed_carry_is_refused() {
    let (keys, other) = (Keys::new(7), Keys::new(8));
    let kernel = other.kernel(3, Trailer::Enrolled);
    assert_eq!(
        compose(&RAW, IMAGE_END, &kernel, &keys.trust(0)),
        Err(Refusal::Kernel(Refused::Signer))
    );
    let mut object =
        compose(&RAW, IMAGE_END, &keys.kernel(3, Trailer::Enrolled), &keys.trust(0)).unwrap();
    object[IMAGE_END as usize + 16 + 100] ^= 1;
    let got = check(&object, IMAGE_END, &keys.trust(0));
    let both = Refused::Signature { ed25519: false, mldsa65: false };
    assert_eq!(got, Err(Refusal::Kernel(both)));
}

#[test]
fn the_floor_and_the_trailer_are_required() {
    let keys = Keys::new(7);
    let low = compose(&RAW, IMAGE_END, &keys.kernel(4, Trailer::Enrolled), &keys.trust(5));
    assert_eq!(low, Err(Refusal::NotAdmitted(NotAdmitted::BelowFloor { index: 4, floor: 5 })));
    let bare = compose(&RAW, IMAGE_END, &keys.kernel(5, Trailer::Absent), &keys.trust(5));
    assert_eq!(bare, Err(Refusal::NotAdmitted(NotAdmitted::NoProof)));
}

#[test]
fn a_forged_trailer_or_another_root_is_refused() {
    let keys = Keys::new(7);
    let attestation = Err(Refusal::NotAdmitted(NotAdmitted::Attestation));
    let forged = compose(&RAW, IMAGE_END, &keys.kernel(5, Trailer::Forged), &keys.trust(5));
    assert_eq!(forged, attestation);
    let mut elsewhere = keys.trust(5);
    elsewhere.attest_root[0] ^= 1;
    let got = compose(&RAW, IMAGE_END, &keys.kernel(5, Trailer::Enrolled), &elsewhere);
    assert_eq!(got, attestation);
    // The stage checks the floor first, so the proof of an older kernel is never run.
    let old = compose(&RAW, IMAGE_END, &keys.kernel(4, Trailer::Forged), &keys.trust(5));
    assert_eq!(old, Err(Refusal::NotAdmitted(NotAdmitted::BelowFloor { index: 4, floor: 5 })));
}

#[test]
fn a_stage_longer_than_its_image_is_refused() {
    let keys = Keys::new(7);
    let got =
        compose(&RAW, RAW.len() as u64 - 1, &keys.kernel(1, Trailer::Enrolled), &keys.trust(0));
    assert_eq!(got, Err(Refusal::StageLongerThanImage));
}

#[test]
fn image_end_is_read_from_the_stage_elf() {
    let elf = stage_elf("__image_end", IMAGE_END);
    assert_eq!(elf_symbol::symbol(&elf, "__image_end"), Ok(IMAGE_END));
    assert_eq!(elf_symbol::symbol(&elf, "__image_start"), Err(elf_symbol::ElfError::NoSymbol));
    for cut in 1..elf.len() {
        assert!(elf_symbol::symbol(&elf[..cut], "__image_end").is_err(), "cut at {cut}");
    }
    let mut x86 = elf.clone();
    x86[0x12] = 62;
    assert_eq!(elf_symbol::symbol(&x86, "__image_end"), Err(elf_symbol::ElfError::NotStageElf));
}
