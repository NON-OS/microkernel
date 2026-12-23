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

//! A full volume. Files fill it until a write is refused for room even
//! after a reclaim; then, recorded, the refused write again, the removal of
//! one file, a reclaim and the write once more. The refusal changes nothing
//! on the disk or in the tree, and every cut mounts one of the trees the
//! calls passed through, which then takes a write once room is made.

use super::judge::go_on;
use super::plan::State;
use super::scene::{every_cut, scene};
use super::tree::read_tree;
use super::volume::{one_at_a_time, reclaim, KEY};
use crate::fs::blockfs::{self, BlockFsError, BlockFsMount, MODE_FILE};

const BODY: usize = 20_000;

fn body(n: usize) -> Vec<u8> {
    (0..BODY).map(|i| (i * 31 + n * 7) as u8).collect()
}

fn name(n: usize) -> Vec<u8> {
    format!("/f{n}").into_bytes()
}

fn write_with_room(m: &mut BlockFsMount, path: &[u8], data: &[u8]) -> Result<(), BlockFsError> {
    match blockfs::write_path(&KEY, m, path, data) {
        Err(BlockFsError::OutOfSpace) if reclaim(m)? > 0 => {
            blockfs::write_path(&KEY, m, path, data)
        }
        other => other,
    }
}

/// Files until one write is refused for room; the count written whole.
fn fill(m: &mut BlockFsMount) -> usize {
    for n in 0.. {
        blockfs::create_path(&KEY, m, &name(n), MODE_FILE).expect("a node for the file");
        match write_with_room(m, &name(n), &body(n)) {
            Ok(()) => {}
            Err(BlockFsError::OutOfSpace) => return n,
            Err(e) => panic!("file {n}: {e:?}"),
        }
    }
    unreachable!()
}

fn full(n: usize) -> State {
    let mut s: State = (0..n).map(|i| (name(i), Some(body(i)))).collect();
    s.insert(name(n), Some(Vec::new()));
    s
}

#[test]
fn a_write_refused_for_room_changes_nothing_and_a_removal_makes_it() {
    let _one = one_at_a_time();
    let filled = std::cell::Cell::new(0);
    let s = scene(
        |m| filled.set(fill(m)),
        |m| {
            let kept = filled.get();
            let before = read_tree(m).expect("the full tree");
            assert_eq!(before, full(kept));
            assert_eq!(write_with_room(m, &name(kept), &body(kept)), Err(BlockFsError::OutOfSpace));
            assert_eq!(read_tree(m).expect("the tree"), before, "a refused write changed the tree");
            blockfs::unlink_path(&KEY, m, &name(0)).expect("unlink");
            assert!(reclaim(m).expect("reclaim") > 0, "the removed file gave no room");
            write_with_room(m, &name(kept), &body(kept)).expect("the write, with room made");
        },
    );
    let kept = filled.get();
    assert!(kept >= 3, "the volume held only {kept} files");
    let mut gone = full(kept);
    gone.remove(&name(0));
    let mut written = gone.clone();
    written.insert(name(kept), Some(body(kept)));
    let states = [full(kept), gone.clone(), written.clone()];
    let (count, failed) = every_cut(&s, 0xF011, |m, got| {
        let Some(at) = states.iter().position(|st| st == got) else {
            return Err("a tree no call left".into());
        };
        if at == 0 {
            blockfs::unlink_path(&KEY, m, &name(0)).map_err(|e| format!("unlink {e:?}"))?;
            return go_on(m, &gone);
        }
        go_on(m, &states[at])
    });
    println!("{count} cuts of a full volume, {} failed", failed.len());
    assert!(
        failed.is_empty(),
        "{} of {count} failed; first: {:#?}",
        failed.len(),
        &failed[..failed.len().min(5)]
    );
}
