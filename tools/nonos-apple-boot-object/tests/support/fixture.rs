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

//! The enrolled test kernel (tests/fixture) signed under throwaway keys
//! and given its trailer by the tools' own library code, and a stage ELF
//! that holds one symbol.

use ed25519_dalek_signer::{Signer as _, SigningKey};
use embed_trailer::{assemble_attested_image, SignedKernel};
use nonos_apple_boot_object::Trust;
use nonos_capsule_sign::algs::mldsa65::MlDsa65;
use nonos_capsule_sign::algs::Signer as _;
use nonos_sign_kernel::constants::SIG_ALG_ED25519_MLDSA65;
use nonos_sign_kernel::{release_signature_blob, signed_message};

const KERNEL: &[u8] = include_bytes!("../fixture/kernel.elf");
const TRAILER: &[u8] = include_bytes!("../fixture/kernel.trailer");
/// The root of the enrolment, read from its committed transcript `root` line:
/// the 32-byte kernel_root.bin itself is not in the repository (`*.bin` is
/// ignored), and the transcript records the same bytes.
pub const ROOT: [u8; 32] = root_of(include_str!("../fixture/kernel_root.bin.transcript"));

const fn root_of(transcript: &str) -> [u8; 32] {
    let t = transcript.as_bytes();
    let mut i = 0;
    while i + 5 + 64 <= t.len() {
        let line_start = i == 0 || t[i - 1] == b'\n';
        if line_start
            && t[i] == b'r'
            && t[i + 1] == b'o'
            && t[i + 2] == b'o'
            && t[i + 3] == b't'
            && t[i + 4] == b' '
        {
            let mut out = [0u8; 32];
            let mut k = 0;
            while k < 32 {
                out[k] = (nibble(t[i + 5 + 2 * k]) << 4) | nibble(t[i + 6 + 2 * k]);
                k += 1;
            }
            return out;
        }
        i += 1;
    }
    panic!("the transcript has no root line");
}

const fn nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        _ => panic!("the transcript's root is not lowercase hex"),
    }
}

/// What follows the signature in the image.
#[derive(Clone, Copy)]
pub enum Trailer {
    /// The trailer of the enrolment.
    Enrolled,
    /// The trailer of the enrolment with one byte of its proof changed.
    Forged,
    /// None at all.
    Absent,
}

pub struct Keys {
    ed: SigningKey,
    pq_pub: Vec<u8>,
    pq_seed: Vec<u8>,
}

impl Keys {
    pub fn new(seed: u8) -> Self {
        let pair = MlDsa65::keygen_random().expect("ML-DSA-65 keypair");
        Keys { ed: SigningKey::from_bytes(&[seed; 32]), pq_pub: pair.pubkey, pq_seed: pair.seed }
    }

    pub fn trust(&self, floor: u32) -> Trust {
        Trust {
            ed25519: self.ed.verifying_key().to_bytes(),
            mldsa65: Box::new(self.pq_pub.as_slice().try_into().expect("ML-DSA-65 key length")),
            attest_root: ROOT,
            floor,
        }
    }

    /// The enrolled kernel signed at `index`, followed by `trailer`.
    pub fn kernel(&self, index: u32, trailer: Trailer) -> Vec<u8> {
        let elf = KERNEL.to_vec();
        let message = signed_message(&elf, index);
        let ed_sig = self.ed.sign(&message).to_bytes();
        let pq_sig = MlDsa65::sign(&self.pq_seed, &message).expect("ML-DSA-65 signature");
        let ed_pub = self.ed.verifying_key().to_bytes();
        let signature = release_signature_blob(&ed_pub, &ed_sig, &self.pq_pub, &pq_sig);
        let signed = SignedKernel {
            raw_bytes: Vec::new(),
            kernel_bytes: elf,
            signature,
            signature_algorithm: SIG_ALG_ED25519_MLDSA65,
            rollback_index: index,
        };
        let trailer = match trailer {
            Trailer::Enrolled => TRAILER.to_vec(),
            Trailer::Forged => {
                let mut t = TRAILER.to_vec();
                let last = t.len() - 1;
                t[last - 64] ^= 0x01;
                t
            }
            Trailer::Absent => Vec::new(),
        };
        assemble_attested_image(&signed, trailer).data
    }
}

/// A little-endian aarch64 ELF64 whose symbol table holds `name` = `value`.
pub fn stage_elf(name: &str, value: u64) -> Vec<u8> {
    let mut strtab = vec![0u8];
    strtab.extend_from_slice(name.as_bytes());
    strtab.push(0);
    let mut symtab = vec![0u8; 24];
    let mut sym = [0u8; 24];
    sym[..4].copy_from_slice(&1u32.to_le_bytes());
    sym[8..16].copy_from_slice(&value.to_le_bytes());
    symtab.extend_from_slice(&sym);
    let (sym_off, str_off) = (64u64, 64 + symtab.len() as u64);
    let shoff = str_off + strtab.len() as u64;
    let mut elf = vec![0u8; 64];
    elf[..6].copy_from_slice(b"\x7fELF\x02\x01");
    elf[0x12..0x14].copy_from_slice(&183u16.to_le_bytes());
    elf[0x28..0x30].copy_from_slice(&shoff.to_le_bytes());
    elf[0x3A..0x3C].copy_from_slice(&64u16.to_le_bytes());
    elf[0x3C..0x3E].copy_from_slice(&3u16.to_le_bytes());
    elf.extend_from_slice(&symtab);
    elf.extend_from_slice(&strtab);
    let section = |kind: u32, off: u64, size: u64, link: u32| {
        let mut h = [0u8; 64];
        h[4..8].copy_from_slice(&kind.to_le_bytes());
        h[0x18..0x20].copy_from_slice(&off.to_le_bytes());
        h[0x20..0x28].copy_from_slice(&size.to_le_bytes());
        h[0x28..0x2C].copy_from_slice(&link.to_le_bytes());
        h
    };
    elf.extend_from_slice(&[0u8; 64]);
    elf.extend_from_slice(&section(2, sym_off, symtab.len() as u64, 2));
    elf.extend_from_slice(&section(3, str_off, strtab.len() as u64, 0));
    elf
}
