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

use crate::image::{cut, FOOTER};

/// A `kernel.bin`: kernel bytes, the trailer, then the footer naming both.
fn image(kernel: &[u8], trailer: &[u8], flags: u16, total_off: u64) -> Vec<u8> {
    let mut d = [kernel, trailer].concat();
    let mut f = [0u8; FOOTER];
    f[..8].copy_from_slice(b"NONOSIMG");
    f[8..10].copy_from_slice(&1u16.to_le_bytes());
    f[10..12].copy_from_slice(&flags.to_le_bytes());
    let total = (d.len() + FOOTER) as u64 + total_off;
    f[16..24].copy_from_slice(&total.to_le_bytes());
    f[28..32].copy_from_slice(&(kernel.len() as u32).to_le_bytes());
    f[40..44].copy_from_slice(&(kernel.len() as u32).to_le_bytes());
    f[44..48].copy_from_slice(&(trailer.len() as u32).to_le_bytes());
    d.extend_from_slice(&f);
    d
}

#[test]
fn the_footer_names_the_kernel_and_the_trailer() {
    let d = image(b"\x7fELF kernel", b"NATTV4 trailer", 1, 0);
    let c = cut(&d).unwrap();
    assert_eq!((c.kernel, c.trailer), (&b"\x7fELF kernel"[..], &b"NATTV4 trailer"[..]));
}

#[test]
fn a_footer_that_does_not_hold_together_gives_nothing() {
    assert!(cut(&image(b"k", b"t", 0, 0)).is_none(), "no proof flag");
    assert!(cut(&image(b"k", b"t", 1, 1)).is_none(), "another total size");
    assert!(cut(&image(b"k", b"", 1, 0)).is_none(), "an empty proof");
    let mut d = image(b"k", b"t", 1, 0);
    let at = d.len() - FOOTER + 44;
    d[at..at + 4].copy_from_slice(&1000u32.to_le_bytes());
    assert!(cut(&d).is_none(), "a proof past the file");
    let mut d = image(b"k", b"t", 1, 0);
    d[at..at + 4].copy_from_slice(&10u32.to_le_bytes());
    assert!(cut(&d).is_none(), "a proof that runs into the footer");
    let mut d = image(b"k", b"t", 1, 0);
    let at = d.len() - FOOTER;
    d[at] = b'X';
    assert!(cut(&d).is_none(), "no magic");
    assert!(cut(&[0; 10]).is_none());
}

#[test]
fn a_kernel_bin_is_measured_by_its_kernel_bytes_alone() {
    use crate::image::measure;
    use crate::Slot;
    let d = image(b"\x7fELF kernel", b"NATTV4 trailer", 1, 0);
    let k = *blake3::hash(b"\x7fELF kernel").as_bytes();
    assert_eq!(measure(Slot::Kernel, &d), Some(k));
    assert_eq!(measure(Slot::Kernel, b"\x7fELF kernel"), Some(k));
    assert_eq!(measure(Slot::Loader, b"not a PE"), None);
}
