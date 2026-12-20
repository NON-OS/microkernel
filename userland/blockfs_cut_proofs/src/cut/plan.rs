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

//! The workload: the calls the kernel volume makes for its callers (make a
//! directory, make a file, replace a file whole, remove a name), chosen by a
//! seed, and the tree each call leaves when it returns.

use std::collections::BTreeMap;

use crate::disk::Mix;

/// Every path below the root: a directory (None) or a file and its bytes.
pub type State = BTreeMap<Vec<u8>, Option<Vec<u8>>>;

#[derive(Clone, Debug)]
pub enum Step {
    Mkdir(Vec<u8>),
    Create(Vec<u8>),
    Write(Vec<u8>, Vec<u8>),
    Unlink(Vec<u8>),
}

impl Step {
    /// The tree after this call returns, from the tree before it.
    pub fn after(&self, before: &State) -> State {
        let mut s = before.clone();
        match self {
            Step::Mkdir(p) => s.insert(p.clone(), None),
            Step::Create(p) => s.insert(p.clone(), Some(Vec::new())),
            Step::Write(p, d) => s.insert(p.clone(), Some(d.clone())),
            Step::Unlink(p) => s.remove(p),
        };
        s
    }
}

/// Most files small, one write in eight from 4 KiB to 40 KiB, so index trees
/// of more than one level are cut too.
fn bytes(mix: &mut Mix) -> Vec<u8> {
    let len = if mix.below(8) == 0 { 4096 + mix.below(36_864) } else { mix.below(1500) };
    (0..len).map(|_| mix.draw() as u8).collect()
}

fn path(dir: &[u8], kind: u8, n: usize) -> Vec<u8> {
    let mut p = dir.to_vec();
    p.push(b'/');
    p.push(kind);
    p.extend_from_slice(n.to_string().as_bytes());
    p
}

/// `count` calls; at most 3 directories and 10 files live at once, so the
/// live data stays well inside the volume and every refusal for room is one
/// a reclaim answers.
pub fn plan(seed: u64, count: usize) -> Vec<Step> {
    let mut mix = Mix::new(seed);
    let mut dirs: Vec<Vec<u8>> = vec![Vec::new()];
    let mut files: Vec<Vec<u8>> = Vec::new();
    let mut steps = Vec::new();
    let mut n = 0;
    while steps.len() < count {
        n += 1;
        let pick = mix.below(100);
        if pick < 6 && dirs.len() < 4 {
            let p = path(&dirs[0], b'd', n);
            dirs.push(p.clone());
            steps.push(Step::Mkdir(p));
        } else if (pick < 30 || files.is_empty()) && files.len() < 10 {
            let dir = dirs[mix.below(dirs.len() as u64) as usize].clone();
            let p = path(&dir, b'f', n);
            files.push(p.clone());
            steps.push(Step::Create(p.clone()));
            steps.push(Step::Write(p, bytes(&mut mix)));
        } else if pick < 85 && !files.is_empty() {
            let p = files[mix.below(files.len() as u64) as usize].clone();
            steps.push(Step::Write(p, bytes(&mut mix)));
        } else if !files.is_empty() {
            let p = files.swap_remove(mix.below(files.len() as u64) as usize);
            steps.push(Step::Unlink(p));
        }
    }
    steps
}
