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

//! A USB stick pulled out part way through a run of calls, at every request
//! the run sends. From the pull on, the device answers nothing: each call
//! fails as a device that is gone, never as anything else and never as done.
//! Plugged back in, with whatever its cache had not yet put down lost, the
//! volume mounts with every call that returned still there, and takes a new
//! file.

use super::judge::go_on;
use super::plan::{State, Step};
use super::tree::read_tree;
use super::volume::{forget_reclaim, one_at_a_time, restart, KEY, SECTORS};
use crate::disk::{self, after_cut, Cut, Disk};
use crate::fs::blockfs::{self, BlockFsError, BlockFsMount, MODE_FILE};
use crate::fs::cryptoblock::CryptoBlockError;

fn bytes(seed: u8, len: usize) -> Vec<u8> {
    (0..len).map(|i| (i as u8).wrapping_mul(29).wrapping_add(seed)).collect()
}

fn calls() -> Vec<Step> {
    vec![
        Step::Write(b"/doc".to_vec(), bytes(2, 9000)),
        Step::Create(b"/n1".to_vec()),
        Step::Write(b"/n1".to_vec(), bytes(3, 5000)),
        Step::Unlink(b"/doc".to_vec()),
        Step::Create(b"/doc2".to_vec()),
        Step::Write(b"/doc2".to_vec(), bytes(4, 12_000)),
    ]
}

fn call(m: &mut BlockFsMount, step: &Step) -> Result<(), BlockFsError> {
    match step {
        Step::Create(p) => blockfs::create_path(&KEY, m, p, MODE_FILE).map(drop),
        Step::Write(p, d) => blockfs::write_path(&KEY, m, p, d),
        Step::Unlink(p) => blockfs::unlink_path(&KEY, m, p),
        Step::Mkdir(_) => unreachable!(),
    }
}

/// The device gone, as blockfs reports it.
fn gone(e: &BlockFsError) -> bool {
    matches!(e, BlockFsError::CryptoBlock(CryptoBlockError::DeviceUnavailable))
}

/// A fresh volume holding the old /doc, mounted: its image, and the mount.
fn fresh() -> (std::collections::HashMap<u64, disk::Sector>, BlockFsMount) {
    restart(Disk { sectors: SECTORS, ..Disk::default() });
    let mut m = blockfs::format(&KEY, [9; 16]).expect("format");
    forget_reclaim(&m);
    blockfs::create_path(&KEY, &mut m, b"/doc", MODE_FILE).expect("create");
    blockfs::write_path(&KEY, &mut m, b"/doc", &bytes(1, 3000)).expect("write");
    let base = disk::take().image;
    disk::install(Disk { sectors: SECTORS, image: base.clone(), ..Disk::default() });
    (base, m)
}

/// The trees after each call, and the requests the whole run sends.
fn uncut() -> (Vec<State>, usize) {
    let (_, mut m) = fresh();
    let mut states = vec![read_tree(&m).expect("the tree")];
    for step in calls() {
        call(&mut m, &step).expect("an uncut call");
        states.push(step.after(states.last().expect("a state")));
    }
    (states, disk::take().events.len())
}

#[test]
fn a_stick_pulled_at_any_request_fails_plainly_and_mounts_again() {
    let _one = one_at_a_time();
    let (states, requests) = uncut();
    assert!(requests > 10, "the run sent only {requests} requests");
    let mut failed = Vec::new();
    for at in 0..=requests {
        let (base, mut m) = fresh();
        disk::dies_after(at);
        let mut done = 0;
        let mut pulled = false;
        for (i, step) in calls().iter().enumerate() {
            match call(&mut m, step) {
                Ok(()) if !pulled => done = i + 1,
                Ok(()) => failed.push(format!("pull at {at}: call {i} done after the pull")),
                Err(e) if gone(&e) => pulled = true,
                Err(e) => failed.push(format!("pull at {at}: call {i} failed as {e:?}")),
            }
        }
        let events = disk::take().events;
        for draw in 0..3 {
            let image = after_cut(
                &base,
                &events,
                Cut { at: events.len(), seed: (at as u64) << 4 | draw, torn: false },
            );
            restart(Disk { sectors: SECTORS, image, ..Disk::default() });
            let judged =
                blockfs::mount(&KEY).map_err(|e| format!("mount: {e:?}")).and_then(|mut m| {
                    forget_reclaim(&m);
                    let got = read_tree(&m).map_err(|e| format!("read: {e:?}"))?;
                    match (done..=done + 1).find(|&i| i < states.len() && states[i] == got) {
                        Some(_) => go_on(&mut m, &got),
                        None => Err(format!("a tree from before call {done} returned, or none")),
                    }
                });
            if let Err(e) = judged {
                failed.push(format!("pull at {at}, draw {draw}: {e}"));
            }
        }
    }
    println!("{} pulls, {} failed", requests + 1, failed.len());
    assert!(
        failed.is_empty(),
        "{} failed; first: {:#?}",
        failed.len(),
        &failed[..failed.len().min(5)]
    );
}
