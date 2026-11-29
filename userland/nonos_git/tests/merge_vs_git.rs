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
//! `merge_file` against `git merge` itself, byte for byte: random bases with
//! two random edits, one per branch, merged by git and by this, compared on
//! the merged file, conflict markers included, and on whether it conflicted.

mod common;

use std::fs;
use std::process::Command;

use common::{git, git_available, Scratch};
use nonos_git::{merge_file, MergeLevel};

const LINES: [&str; 10] =
    ["a\n", "b\n", "c\n", "\n", "}\n", "fn main() {\n", "    x\n", "    y\n", "// note\n", "--\n"];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn base(rng: &mut Rng, most: u64) -> Vec<String> {
    (0..rng.below(most) + 1)
        .map(|_| LINES[rng.below(LINES.len() as u64) as usize].to_string())
        .collect()
}

fn edit(rng: &mut Rng, from: &[String], most: u64) -> Vec<String> {
    let mut lines = from.to_vec();
    for _ in 0..rng.below(most) + 1 {
        match rng.below(3) {
            0 if !lines.is_empty() => {
                let at = rng.below(lines.len() as u64) as usize;
                lines.remove(at);
            }
            1 => {
                let at = rng.below(lines.len() as u64 + 1) as usize;
                lines.insert(at, LINES[rng.below(LINES.len() as u64) as usize].to_string());
            }
            _ if !lines.is_empty() => {
                let at = rng.below(lines.len() as u64) as usize;
                lines[at] = LINES[rng.below(LINES.len() as u64) as usize].to_string();
            }
            _ => {}
        }
    }
    lines
}

fn bytes(lines: &[String], no_eol: bool) -> Vec<u8> {
    let mut out = lines.concat().into_bytes();
    if no_eol && out.ends_with(b"\n") {
        out.pop();
    }
    out
}

fn one(seed: u64, size: u64, edits: u64) -> bool {
    let mut rng = Rng(seed | 1);
    let b = base(&mut rng, size);
    let o = edit(&mut rng, &b, edits);
    let t = edit(&mut rng, &b, edits);
    let (eb, eo, et) = (rng.below(8) == 0, rng.below(8) == 0, rng.below(8) == 0);
    let (b, o, t) = (bytes(&b, eb), bytes(&o, eo), bytes(&t, et));

    let scratch = Scratch::new(&format!("merge_vs_git_{seed}"));
    let dir = &scratch.path;
    let c = |args: &[&str]| {
        let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@e"];
        all.extend_from_slice(args);
        git(dir, &all)
    };
    c(&["init", "--quiet", "-b", "main"]);
    fs::write(dir.join("f"), &b).unwrap();
    c(&["add", "f"]);
    c(&["commit", "--quiet", "--allow-empty", "-m", "base"]);
    c(&["checkout", "--quiet", "-b", "side"]);
    fs::write(dir.join("f"), &t).unwrap();
    c(&["commit", "--quiet", "--allow-empty", "-am", "theirs"]);
    c(&["checkout", "--quiet", "main"]);
    fs::write(dir.join("f"), &o).unwrap();
    c(&["commit", "--quiet", "--allow-empty", "-am", "ours"]);
    let status = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@e",
            "merge",
            "--quiet",
            "--no-edit",
            "side",
        ])
        .output()
        .unwrap();
    let theirs_result = fs::read(dir.join("f")).unwrap();
    let git_conflicted = !status.status.success();

    let ours_result = merge_file(&b, &o, &t, b"HEAD", b"side", MergeLevel::Zealous).expect("merge");
    assert_eq!(
        String::from_utf8_lossy(&ours_result.content),
        String::from_utf8_lossy(&theirs_result),
        "seed {seed}: merged file differs\nbase {:?}\nours {:?}\ntheirs {:?}",
        String::from_utf8_lossy(&b),
        String::from_utf8_lossy(&o),
        String::from_utf8_lossy(&t)
    );
    assert_eq!(ours_result.conflicts > 0, git_conflicted, "seed {seed}: conflict or not");
    git_conflicted
}

#[test]
fn small_files_merge_as_git_merges_them() {
    if !git_available() {
        return;
    }
    let conflicted =
        (1..=300u64).filter(|s| one(s.wrapping_mul(0x9E37_79B9_7F4A_7C15), 20, 4)).count();
    // Both kinds must be exercised, or the comparison proves little.
    assert!(conflicted > 30 && conflicted < 270, "{conflicted} of 300 conflicted");
}

#[test]
fn larger_files_merge_as_git_merges_them() {
    if !git_available() {
        return;
    }
    let conflicted =
        (1..=40u64).filter(|s| one(s.wrapping_mul(0xC2B2_AE3D_27D4_EB4F), 400, 40)).count();
    assert!(conflicted > 4, "{conflicted} of 40 conflicted");
}
