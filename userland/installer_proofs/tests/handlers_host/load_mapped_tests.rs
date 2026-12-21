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
//! The image of a launcher in a mapping of its own (ADR 0004, cost page, the
//! installer, M2 of the hostile review): read into fresh pages, never the
//! heap, and unmapped once the load returns, whatever it answered; and each
//! record of a launcher capped at its kernel bound.

use crate::alloc_watch::held_after;
use crate::fixtures::{path, put_artifacts, EXTS, NAME, RECORDS};
use crate::frame::{by_name, by_name_payload, einval, frame, reply};
use crate::mounts::caps_of::hold;
use crate::protocol::OP_LOAD_BY_NAME;
use crate::{clients::vfs, syscall, CAPS_OF_SPAWN_WINDOW as WINDOW};
use crate::{maps, stream};

const LAUNCHER: u32 = 50;

fn load() -> Vec<u8> {
    hold(&[(LAUNCHER, WINDOW)]);
    syscall::reset(3);
    by_name(&frame(OP_LOAD_BY_NAME, &by_name_payload(0x18, &[])), LAUNCHER)
}

#[test]
fn a_launcher_record_past_its_kernel_bound_is_refused_and_its_image_unmapped() {
    for (i, cap) in RECORDS.iter().enumerate() {
        put_artifacts(NAME, None);
        vfs::put(&path(NAME, EXTS[i + 1]), vec![7; *cap as usize + 1]);
        maps::reset();
        assert_eq!(load(), einval(), "record {i}");
        assert!(syscall::take().is_empty(), "record {i} past its bound reached the load");
        assert!(maps::live().is_empty(), "the image stayed mapped");
    }
}

/// The image of a launcher lies in a mapping the size of its pages, out of
/// the heap, and is unmapped once the load returns.
#[test]
fn a_launcher_image_is_loaded_from_its_mapping_and_unmapped_after_the_load() {
    let n = 5 * 1024 * 1024 + 3;
    put_artifacts(NAME, None);
    vfs::put(&path(NAME, EXTS[0]), vec![0xE1; n]);
    maps::reset();
    let (len, held) = held_after(|| {
        assert_eq!(load(), reply(0, &3u32.to_le_bytes()));
        syscall::take().remove(0).blobs[0].len()
    });
    assert_eq!(len, n);
    assert_eq!((maps::made(), maps::live()), (vec![n.next_multiple_of(4096)], vec![]));
    assert!(held < 1 << 20, "{held} bytes still held after the reply");
}

/// A read that fails mid-image refuses the load and still unmaps the image.
#[test]
fn a_launcher_image_whose_read_fails_is_refused_and_unmapped() {
    put_artifacts(NAME, None);
    vfs::put(&path(NAME, EXTS[0]), vec![0xE1; 200_000]);
    stream::fail_reads(&path(NAME, EXTS[0]));
    maps::reset();
    assert_eq!(load(), einval());
    stream::reset();
    assert!(syscall::take().is_empty(), "a cut image reached the load syscall");
    assert_eq!((maps::made(), maps::live()), (vec![200_704], vec![]), "left mapped");
}

/// An image written between its length and its read is refused, never read
/// past the length vfs gave, and its mapping unmapped.
#[test]
fn a_launcher_image_grown_after_its_length_is_refused_and_unmapped() {
    put_artifacts(NAME, None);
    vfs::grow_after_lookup(&path(NAME, EXTS[0]), vec![0xE1; 9000]);
    maps::reset();
    assert_eq!(load(), einval());
    assert!(syscall::take().is_empty(), "a grown image reached the load syscall");
    assert_eq!((maps::made(), maps::live()), (vec![4096], vec![]), "left mapped");
}
