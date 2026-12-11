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

//! The group and chunk checks over a real digest tree. The first 8 of the input
//! bytes pick a byte to flip, and the rest is the data. The tree is made as
//! the writer makes it. Then:
//! - every chunk passes against its group, and every group against the list;
//! - a byte flipped in the data, a chunk digest or the group list is refused
//!   at the level that holds it, and nowhere else.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_pkg_drive::groups::Group;
use nonos_pkg_drive::layout::{chunks, groups, CHUNK_BYTES};
use nonos_pkg_drive::{digest, Error, Groups, Header, Role};

fn header(data_bytes: u64, list: &[u8]) -> Header {
    Header {
        role: Role::Models,
        table_off: 4096,
        table_bytes: 8,
        groups_off: 0,
        groups: groups(chunks(data_bytes)),
        digests_off: 0,
        data_off: 0,
        data_bytes,
        image_bytes: 0,
        table_digest: [0; 32],
        groups_digest: digest::groups(list),
        label: [0; 32],
        serial: 0,
    }
}

fuzz_target!(|input: &[u8]| {
    let Some((pick, data)) = input.split_first_chunk::<8>() else { return };
    let pick = u64::from_le_bytes(*pick);
    let cs: Vec<&[u8]> = data.chunks(CHUNK_BYTES as usize).collect();
    let digests: Vec<u8> = cs.iter().flat_map(|c| digest::chunk(c)).collect();
    let list: Vec<u8> = digests.chunks(CHUNK_BYTES as usize).flat_map(digest::group).collect();
    let h = header(data.len() as u64, &list);
    let groups = Groups::check(&h, &list).expect("the writer's list");
    let group_of = |g: u64, digests: &[u8]| {
        let (off, len) = groups.span(g).expect("a group of the drive");
        groups.group(g, &digests[off as usize..off as usize + len])
    };
    for (c, bytes) in cs.iter().enumerate() {
        let g = group_of(Group::of(c as u64), &digests).expect("the writer's group");
        g.chunk(c as u64, bytes).expect("the writer's chunk");
    }
    if data.is_empty() {
        return;
    }
    let (c, at) = ((pick % data.len() as u64) / CHUNK_BYTES, (pick % data.len() as u64) % CHUNK_BYTES);
    let mut bad = cs[c as usize].to_vec();
    bad[at as usize] ^= 1 << (pick >> 61);
    let g = group_of(Group::of(c), &digests).unwrap();
    assert_eq!(g.chunk(c, &bad), Err(Error::Digest));
    let mut bad = digests.clone();
    bad[(pick % digests.len() as u64) as usize] ^= 1;
    let hit = (pick % digests.len() as u64) / CHUNK_BYTES;
    assert_eq!(group_of(hit, &bad).err(), Some(Error::Digest));
    let mut bad = list.clone();
    bad[(pick % (list.len() as u64)) as usize] ^= 1;
    assert_eq!(Groups::check(&h, &bad).err(), Some(Error::Digest));
});
