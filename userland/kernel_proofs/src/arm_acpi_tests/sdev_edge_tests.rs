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

//! SDEV entries at their edges, as the parser has always read them: a
//! namespace path ends at its first NUL or with the entry, PCI hops are
//! whole pairs, at most eight, and a start bus past 255 passes the entry over.

use super::build::*;
use crate::arm_acpi::sdev::{sdev, SecureDevice};

fn acpi(path: &[u8]) -> Vec<u8> {
    let len = 16 + path.len();
    let head = [vec![0, 0], u16le(len as u16), u16le(16), u16le(path.len() as u16)].concat();
    [head, vec![0; 8], path.to_vec()].concat()
}

fn pci(bus: u16, path: &[u8]) -> Vec<u8> {
    let len = 16 + path.len();
    let head = [vec![1, 0], u16le(len as u16), u16le(0), u16le(bus), u16le(16)].concat();
    [head, u16le(path.len() as u16), vec![0; 4], path.to_vec()].concat()
}

fn devices(entries: &[Vec<u8>]) -> Vec<SecureDevice> {
    sdev(&sdt(b"SDEV", 1, &entries.concat())).unwrap().into_iter().map(|e| e.device).collect()
}

#[test]
fn a_namespace_path_ends_at_its_first_nul() {
    let got = devices(&[acpi(b"\\A\0junk"), acpi(b"\\B"), acpi(b"")]);
    let want = [b"\\A".to_vec(), b"\\B".to_vec(), vec![]].map(SecureDevice::Acpi);
    assert_eq!(got, want);
}

#[test]
fn pci_hops_are_whole_pairs_and_at_most_eight() {
    let pci_path = |d: &SecureDevice| match d {
        SecureDevice::Pci { path, .. } => path.clone(),
        _ => panic!("pci"),
    };
    let odd = devices(&[pci(0, &[1, 2, 3])]);
    assert_eq!(pci_path(&odd[0]), [(1, 2)], "a byte past the last pair");
    let many: Vec<u8> = (0..20).collect();
    let capped = devices(&[pci(0, &many)]);
    assert_eq!(pci_path(&capped[0]).len(), 8);
    assert_eq!(pci_path(&capped[0])[7], (14, 15));
}

#[test]
fn a_start_bus_past_255_passes_the_entry_over() {
    assert_eq!(devices(&[pci(256, &[0, 0]), pci(255, &[0, 0])]).len(), 1);
}
