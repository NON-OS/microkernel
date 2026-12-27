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

//! Whether the boot disk carries the store the loader read
//! (src/hardware/block_device/head_verdict.rs): 129 sectors, read 64 at
//! most at a time, and a failed read never agrees or differs.

use super::head_verdict::{confirmed, head_verdict as verdict_in, room_for, Head, HEAD_SECTORS};

const SECTOR: usize = 512;

/// The verdict with room enough, holding stale bytes of the copy itself: a
/// read that fills nothing must not find them.
fn head_verdict<E>(copy: &[u8], read: impl FnMut(u64, &mut [u8]) -> Result<(), E>) -> Head<E> {
    let mut room = copy.to_vec();
    room.resize(room_for(copy), 0);
    verdict_in(copy, &mut room, read)
}

fn store(sectors: usize) -> Vec<u8> {
    (0..sectors * SECTOR).map(|i| (i % 251) as u8).collect()
}

/// A disk holding `disk` from the first sector of the store.
fn reader<'a>(
    disk: &'a [u8],
    asked: &'a mut Vec<(u64, usize)>,
) -> impl FnMut(u64, &mut [u8]) -> Result<(), u8> + 'a {
    move |sector, out| {
        asked.push((sector, out.len() / SECTOR));
        let at = usize::try_from(sector).unwrap() * SECTOR;
        out.copy_from_slice(&disk[at..at + out.len()]);
        Ok(())
    }
}

#[test]
fn the_head_is_the_header_the_table_and_the_first_entry_bytes() {
    assert_eq!(HEAD_SECTORS, 129, "a store whose sector 128 differs is kept");
}

#[test]
fn a_disk_that_starts_as_the_copy_agrees_and_one_sector_more_differs() {
    let copy = store(HEAD_SECTORS);
    let mut asked = Vec::new();
    assert_eq!(head_verdict(&copy, reader(&copy, &mut asked)), Head::Agrees);
    assert_eq!(asked, [(0, 64), (64, 64), (128, 1)], "a read past 64 sectors, or a gap");
    let mut other = copy.clone();
    other[128 * SECTOR + 7] ^= 1;
    assert_eq!(head_verdict(&copy, reader(&other, &mut Vec::new())), Head::Differs);
}

#[test]
fn a_short_copy_is_compared_as_far_as_it_goes() {
    let copy = store(3)[..3 * SECTOR - 100].to_vec();
    let mut disk = store(4);
    disk[3 * SECTOR - 50] ^= 1;
    let mut asked = Vec::new();
    assert_eq!(head_verdict(&copy, reader(&disk, &mut asked)), Head::Agrees);
    assert_eq!(asked, [(0, 3)]);
    disk[3 * SECTOR - 101] ^= 1;
    assert_eq!(head_verdict(&copy, reader(&disk, &mut Vec::new())), Head::Differs);
}

#[test]
fn a_failed_read_is_never_a_verdict() {
    let copy = store(HEAD_SECTORS);
    for fail_at in [0u64, 64, 128] {
        // The buffer is filled right, and the read still says it failed.
        let read = |sector: u64, out: &mut [u8]| {
            let at = usize::try_from(sector).unwrap() * SECTOR;
            out.copy_from_slice(&copy[at..at + out.len()]);
            if sector == fail_at {
                Err(5u8)
            } else {
                Ok(())
            }
        };
        assert_eq!(head_verdict(&copy, read), Head::ReadFailed(5), "at {fail_at}");
    }
}

#[test]
fn no_copy_never_agrees() {
    let read = |_: u64, _: &mut [u8]| -> Result<(), u8> { Ok(()) };
    assert_eq!(head_verdict(&[], read), Head::Differs);
    // A read that fills nothing leaves the fill pattern, never the copy,
    // not even a copy of zeros.
    let copy = vec![0u8; SECTOR];
    let silent = |_: u64, _: &mut [u8]| -> Result<(), u8> { Ok(()) };
    assert_eq!(head_verdict(&copy, silent), Head::Differs);
}

#[test]
fn too_little_room_is_no_verdict() {
    let copy = store(2);
    let mut room = vec![0u8; SECTOR];
    let read = |_: u64, _: &mut [u8]| -> Result<(), u8> { panic!("read with no room") };
    assert_eq!(verdict_in(&copy, &mut room, read), Head::NoRoom);
    assert_eq!(room_for(&copy[..SECTOR + 1]), 2 * SECTOR);
}

/// A head that differs is read again before the disk is failed on it: two
/// reads that differ fail it, one that agrees or fails the second time keeps
/// nothing, and an agreeing or failed first read is not read again.
#[test]
fn a_head_that_differs_is_read_again_before_the_disk_is_failed() {
    let copy = store(3);
    let mut wrong = copy.clone();
    wrong[700] ^= 0xFF;
    let look = |disk: &[u8]| head_verdict(&copy, reader_of(disk));
    assert_eq!(confirmed(look(&wrong), || look(&wrong)), Head::Differs, "it differs both times");
    assert_eq!(confirmed(look(&wrong), || look(&copy)), Head::Unsteady, "one read came back wrong");
    let failed = || Head::<u8>::ReadFailed(5);
    assert_eq!(confirmed(Head::Differs, failed), Head::ReadFailed(5), "nothing known");
    let never = || -> Head<u8> { panic!("read again a head that did not differ") };
    assert_eq!(confirmed(Head::Agrees, never), Head::Agrees);
    assert_eq!(confirmed(Head::ReadFailed(5), never), Head::ReadFailed(5));
}

/// A read of `disk` from the first sector of the store that never fails.
fn reader_of(disk: &[u8]) -> impl FnMut(u64, &mut [u8]) -> Result<(), u8> + '_ {
    move |sector, out| {
        let at = sector as usize * SECTOR;
        out.copy_from_slice(&disk[at..at + out.len()]);
        Ok(())
    }
}
