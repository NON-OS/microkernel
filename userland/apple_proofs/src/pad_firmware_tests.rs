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

//! The firmware of the trackpad as the kernel takes it from the boot: its
//! bytes only when the manifest is in form and lists the file as it is and
//! its header holds; each thing missing or wrong has its own word.

use crate::apple::pad_firmware::{image, NoFirmware, FILE};

fn digest(b: &[u8]) -> [u8; 32] {
    let mut d = [0u8; 32];
    b.iter().enumerate().for_each(|(i, &x)| d[i % 32] ^= x.wrapping_add(i as u8));
    d
}

/// A file whose payload is `payload`, naming its interface at `at`.
fn file(payload: &[u8], at: u32) -> Vec<u8> {
    let words = [0x4644_4948, 1, 20, payload.len() as u32, at];
    let mut f: Vec<u8> = words.iter().flat_map(|w: &u32| w.to_le_bytes()).collect();
    f.extend(payload);
    f
}

fn manifest(name: &str, bytes: &[u8]) -> Vec<u8> {
    let hex: String = digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    format!("NONOS-FIRMWARE 1\nmacos 26.6 25G72\nfile {hex} {} {name}\n", bytes.len()).into_bytes()
}

#[test]
fn a_listed_file_gives_its_payload_for_the_interface() {
    let f = file(&[1, 2, 3, 4, 5], 2);
    let m = manifest(FILE, &f);
    assert_eq!(image(Some(&m), Some(&f), 7, digest), Ok(vec![1, 2, 7, 4, 5]));
    assert_eq!(FILE, "tpmtfw-j813.bin");
}

#[test]
fn whatever_is_missing_or_wrong_is_said() {
    let f = file(&[1, 2, 3], 1);
    let m = manifest(FILE, &f);
    let no = |m: Option<&[u8]>, f: Option<&[u8]>| image(m, f, 7, digest).unwrap_err();
    assert_eq!(no(None, Some(&f)), NoFirmware::NoManifest);
    assert_eq!(no(Some(b"NONOS"), Some(&f)), NoFirmware::Manifest);
    assert_eq!(no(Some(&m), None), NoFirmware::NoFile);
    assert_eq!(no(Some(&manifest("other.bin", &f)), Some(&f)), NoFirmware::Unlisted);
    let mut changed = f.clone();
    changed[21] ^= 1;
    assert_eq!(no(Some(&m), Some(&changed)), NoFirmware::Differs);
    assert_eq!(no(Some(&m), Some(&f[..22])), NoFirmware::Differs);
    let bad = file(&[1, 2, 3], 3);
    assert_eq!(no(Some(&manifest(FILE, &bad)), Some(&bad)), NoFirmware::Header);
}
