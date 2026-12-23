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

//! The kernel identity check: a kernel file is the running kernel only when
//! the span its footer names hashes to what the loader measured, and the
//! loader measured something.

use nonos_disk::is_running_kernel;

const HAS_ZK_PROOF: u16 = 1;

/// `kernel`, a stand-in signature and `proof`, then the 64-byte footer, as
/// the image build signs a kernel file.
fn signed(kernel: &[u8], proof: &[u8]) -> Vec<u8> {
    let mut f = kernel.to_vec();
    let sig_at = f.len() as u32;
    f.extend_from_slice(&[0x5E; 64]);
    let proof_at = f.len() as u32;
    f.extend_from_slice(proof);
    let total = (f.len() + 64) as u64;
    f.extend_from_slice(b"NONOSIMG");
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&HAS_ZK_PROOF.to_le_bytes());
    f.extend_from_slice(&[1, 1, 0, 0]);
    f.extend_from_slice(&total.to_le_bytes());
    let spans = [0, kernel.len() as u32, sig_at, 64, proof_at, proof.len() as u32];
    for v in spans.into_iter().chain([1, 0, 1, 0]) {
        f.extend_from_slice(&v.to_le_bytes());
    }
    f
}

fn kernel() -> Vec<u8> {
    let mut k = b"\x7fELF".to_vec();
    k.extend((0..4096u32).map(|i| (i * 7) as u8));
    k
}

fn measured(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}

#[test]
fn the_file_of_the_running_kernel_is_taken() {
    let k = kernel();
    assert!(is_running_kernel(&signed(&k, &[0xC4; 200]), &measured(&k)));
}

#[test]
fn a_kernel_byte_changed_is_refused() {
    let k = kernel();
    let mut file = signed(&k, &[0xC4; 200]);
    file[100] ^= 1;
    assert!(!is_running_kernel(&file, &measured(&k)));
}

#[test]
fn a_measurement_byte_changed_is_refused() {
    let k = kernel();
    let mut m = measured(&k);
    m[31] ^= 1;
    assert!(!is_running_kernel(&signed(&k, &[0xC4; 200]), &m));
}

#[test]
fn a_loader_that_measured_nothing_is_refused() {
    assert!(!is_running_kernel(&signed(&[], &[0xC4; 200]), &[0; 32]));
    let k = kernel();
    assert!(!is_running_kernel(&signed(&k, &[0xC4; 200]), &[0; 32]));
}

#[test]
fn a_file_with_no_footer_is_refused_though_the_loader_hashes_it_whole() {
    let k = kernel();
    assert!(!is_running_kernel(&k, &measured(&k)));
}

#[test]
fn a_file_with_no_proof_is_refused() {
    let k = kernel();
    assert!(!is_running_kernel(&signed(&k, &[]), &measured(&k)));
}

#[test]
fn a_footer_whose_total_is_off_is_refused() {
    let k = kernel();
    let mut file = signed(&k, &[0xC4; 200]);
    let at = file.len() - 64 + 16;
    file[at] ^= 1;
    assert!(!is_running_kernel(&file, &measured(&k)));
}

#[test]
fn the_hash_of_the_whole_file_is_not_the_kernel() {
    let k = kernel();
    let file = signed(&k, &[0xC4; 200]);
    assert!(!is_running_kernel(&file, &measured(&file)));
}
