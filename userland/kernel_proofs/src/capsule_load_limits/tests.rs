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

//! Any process may call MkCapsuleLoad, and every capsule's signed manifest is
//! public, so what the kernel does with the bytes before the signature check
//! it does for anyone. Each blob took 16 MiB and the arguments were split into
//! one heap string per word first: 16 MiB of "a\0" exhausted the kernel heap
//! and powered the machine off (ledger H-06). Every bound now sits above the
//! real artifacts and below what the heap can lose.

use std::path::Path;

use super::limits::{fits, MAX_ARGS, MAX_CERT, MAX_ELF, MAX_MANIFEST, MAX_TRAILER};

#[test]
fn every_real_artifact_fits_its_bound() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nonos-data/trust/capsules");
    let mut seen = [0usize; 3];
    for entry in std::fs::read_dir(&dir).expect("the trust set") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let len = std::fs::metadata(&path).expect("its size").len();
        let len = u32::try_from(len).expect("under 4 GiB");
        let (kind, max) = if name.ends_with(".nonos_id_cert.bin") {
            (0, MAX_CERT)
        } else if name.ends_with(".manifest.bin") {
            (1, MAX_MANIFEST)
        } else if name.ends_with(".zk_trailer.bin") {
            (2, MAX_TRAILER)
        } else {
            continue;
        };
        assert!(fits(len, max), "{name}: {len} bytes past {max}");
        seen[kind] += 1;
    }
    assert!(seen.iter().all(|&n| n > 100), "the whole trust set was read: {seen:?}");
}

#[test]
fn the_arguments_are_held_to_what_a_process_may_be_given() {
    assert_eq!(MAX_ARGS, 4096 + 1);
    assert!(fits(MAX_ARGS as u32, MAX_ARGS), "a full argv and its trailing NUL");
    assert!(!fits(MAX_ARGS as u32 + 1, MAX_ARGS));
    assert!(!fits(16 * 1024 * 1024, MAX_ARGS), "the 16 MiB of a\\0 that emptied the heap");
}

#[test]
fn an_empty_or_oversized_blob_is_refused_before_any_copy() {
    for max in [MAX_ELF, MAX_CERT, MAX_MANIFEST, MAX_TRAILER, MAX_ARGS] {
        assert!(!fits(0, max), "empty");
        assert!(!fits(max as u32 + 1, max), "one past {max}");
        assert!(!fits(u32::MAX, max), "the most a u32 says");
        assert!(fits(max as u32, max), "exactly {max}");
    }
}

#[test]
fn the_heap_a_request_can_take_is_the_elf_and_little_else() {
    let small = MAX_CERT + MAX_MANIFEST + MAX_TRAILER + MAX_ARGS;
    assert!(small < 2 * 1024 * 1024, "{small}");
    assert_eq!(MAX_ELF, 16 * 1024 * 1024, "one ELF, not five blobs of its size");
}
