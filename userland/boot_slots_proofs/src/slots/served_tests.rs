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

//! What `MkBootFacts` serves past its record: the kernel's trailer as cut
//! from its signed file and the loader's own, whole, for selectors 1 and 2
//! alone; a selector it does not know, a buffer shorter than the trailer and
//! a trailer this boot lacks are refused before any byte moves. Without
//! AttestRead the caller never reaches this: the contract layer gates the
//! number (`cap_table_tests` below).

use super::served::{serve, Refused, Served, Trailer, FACTS, KERNEL_TRAILER, LOADER_TRAILER};
use crate::fixture::{signed_file, trailer, tree, HAS_ZK_PROOF};
use crate::kernel_footer::regions;
use nonos_attest_path::Kind;

fn boot() -> (Vec<u8>, Vec<u8>) {
    let kernel = b"\x7fELF this kernel".to_vec();
    let (_, t) = tree(Kind::Kernel, &[[1; 32]]);
    let file = signed_file(&kernel, &trailer(&t, Kind::Kernel, 0), HAS_ZK_PROOF, 1);
    let (_, l) = tree(Kind::Bootloader, &[[2; 32]]);
    (file, trailer(&l, Kind::Bootloader, 0))
}

/// The trailers of this boot as the kernel finds them (slots/read.rs).
fn of<'a>(file: &'a [u8], loader: &'a [u8]) -> impl Fn(Trailer) -> Option<&'a [u8]> {
    move |w| match w {
        Trailer::Kernel => regions(file).map(|(_, proof)| proof),
        Trailer::Loader => Some(loader),
    }
}

#[test]
fn each_selector_serves_its_own_trailer_whole() {
    let (file, loader) = boot();
    let kernel_proof = regions(&file).unwrap().1.to_vec();
    for (sel, want) in [(KERNEL_TRAILER, &kernel_proof), (LOADER_TRAILER, &loader)] {
        let len = want.len() as u64;
        assert_eq!(serve(sel, 0, of(&file, &loader)), Ok(Served::Size(want.len())));
        for out in [len, len + 1, 1 << 20] {
            assert_eq!(serve(sel, out, of(&file, &loader)), Ok(Served::Copy(&want[..])));
        }
    }
    assert!(kernel_proof.starts_with(b"NATTV4"), "the proof region, not the kernel image");
}

#[test]
fn a_buffer_shorter_than_the_trailer_is_refused_and_never_given_a_prefix() {
    let (file, loader) = boot();
    for (sel, n) in
        [(KERNEL_TRAILER, regions(&file).unwrap().1.len()), (LOADER_TRAILER, loader.len())]
    {
        for out in [1, n as u64 - 1] {
            assert_eq!(serve(sel, out, of(&file, &loader)), Err(Refused::Short));
        }
    }
}

#[test]
fn a_selector_it_does_not_know_is_refused_without_asking_for_bytes() {
    for sel in [FACTS, 3, 4, 0x100, u64::MAX] {
        let asked = std::cell::Cell::new(false);
        let r = serve(sel, 1 << 20, |_| {
            asked.set(true);
            Some(&b"x"[..])
        });
        assert_eq!(r, Err(Refused::Selector), "{sel}");
        assert!(!asked.get(), "{sel}");
    }
}

#[test]
fn a_trailer_this_boot_lacks_is_missing_and_never_empty_bytes() {
    let unsigned = signed_file(b"\x7fELF", &[], 0, 1);
    for sel in [KERNEL_TRAILER, LOADER_TRAILER] {
        assert_eq!(serve(sel, 4096, |_| None), Err(Refused::Missing));
        assert_eq!(serve(sel, 4096, |_| Some(&[][..])), Err(Refused::Missing));
        assert_eq!(serve(sel, 0, |_| None), Err(Refused::Missing));
    }
    let none = |w| match w {
        Trailer::Kernel => regions(&unsigned).map(|(_, p)| p),
        Trailer::Loader => None,
    };
    assert_eq!(serve(KERNEL_TRAILER, 4096, none), Err(Refused::Missing));
}
