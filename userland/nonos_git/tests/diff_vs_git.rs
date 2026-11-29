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
//! `file_diff` against upstream git, byte for byte, over random files.
//!
//! Each case is a pair of contents made from a few likely lines (blank,
//! braces, a function line, repeats), committed as one file each side of a
//! commit pair. `git diff A B` is read back and compared with what
//! `file_diff_with` prints for every file, in path order, with the indent
//! heuristic off and on. Renames are off: rename detection is not
//! implemented yet.

mod common;

use std::fs;

use common::{git, git_available, Scratch};
use nonos_git::{file_diff_opts, frame, DiffOptions, DiffSide, Mode, ObjectKind};

const LINES: [&str; 9] =
    ["a\n", "b\n", "c\n", "\n", "}\n", "fn main() {\n", "    x\n", "_under\n", "$dollar  \n"];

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

fn content_of(rng: &mut Rng, most: u64) -> Vec<u8> {
    let n = rng.below(most);
    let mut out = Vec::new();
    for _ in 0..n {
        out.extend_from_slice(LINES[rng.below(LINES.len() as u64) as usize].as_bytes());
    }
    // Now and then, no newline at the end.
    if !out.is_empty() && rng.below(6) == 0 {
        out.pop();
    }
    out
}

/// `old` edited: lines dropped, added or swapped at random.
fn edit_n(rng: &mut Rng, old: &[u8], most: u64) -> Vec<u8> {
    let mut lines: Vec<Vec<u8>> =
        old.split_inclusive(|b| *b == b'\n').map(|l| l.to_vec()).collect();
    for _ in 0..rng.below(most) + 1 {
        match rng.below(3) {
            0 if !lines.is_empty() => {
                let at = rng.below(lines.len() as u64) as usize;
                lines.remove(at);
            }
            1 => {
                let at = rng.below(lines.len() as u64 + 1) as usize;
                lines.insert(at, LINES[rng.below(LINES.len() as u64) as usize].as_bytes().to_vec());
            }
            _ if !lines.is_empty() => {
                let at = rng.below(lines.len() as u64) as usize;
                lines[at] = LINES[rng.below(LINES.len() as u64) as usize].as_bytes().to_vec();
            }
            _ => {}
        }
    }
    let mut out: Vec<u8> = lines.concat();
    // Keep a missing final newline from turning up mid-file.
    if let Some(pos) = out.iter().position(|&b| b == b'\n') {
        let _ = pos;
    }
    if rng.below(8) == 0 {
        if out.ends_with(b"\n") {
            out.pop();
        } else {
            out.push(b'\n');
        }
    }
    // A line with no newline may only be last: rejoin any that ended up inside.
    let mut fixed = Vec::new();
    let parts: Vec<&[u8]> = out.split_inclusive(|b| *b == b'\n').collect();
    for (i, p) in parts.iter().enumerate() {
        fixed.extend_from_slice(p);
        if i + 1 < parts.len() && !p.ends_with(b"\n") {
            fixed.push(b'\n');
        }
    }
    fixed
}

/// A path, its content before (None: added) and after (None: removed).
type Case = (String, Option<Vec<u8>>, Option<Vec<u8>>);

fn side<'a>(content: &'a [u8]) -> DiffSide<'a> {
    let (_, id) = frame(ObjectKind::Blob, content);
    DiffSide { mode: Mode::File, id, content }
}

fn run(seed: u64, files: usize) {
    run_sized(seed, files, 30, 6)
}

fn run_sized(seed: u64, files: usize, lines: u64, edits: u64) {
    for heuristic in [false, true] {
        for histogram in [false, true] {
            run_mode(seed, files, lines, edits, DiffOptions { heuristic, histogram });
        }
    }
}

fn run_mode(seed: u64, files: usize, lines: u64, edits: u64, opts: DiffOptions) {
    let heuristic = opts.heuristic;
    let indent_cfg =
        if heuristic { "diff.indentHeuristic=true" } else { "diff.indentHeuristic=false" };
    let alg_cfg = if opts.histogram { "diff.algorithm=histogram" } else { "diff.algorithm=myers" };
    let scratch = Scratch::new(&format!("diff_vs_git_{seed}_{heuristic}_{}", opts.histogram));
    let dir = &scratch.path;
    git(dir, &["init", "--quiet", "-b", "main"]);
    let mut rng = Rng(seed);
    let mut cases: Vec<Case> = Vec::new();
    for i in 0..files {
        let path = format!("f{i:05}");
        let old = content_of(&mut rng, lines);
        let new = edit_n(&mut rng, &old, edits);
        let (old, new) = match rng.below(20) {
            0 => (None, Some(new)),
            1 => (Some(old), None),
            _ => (Some(old), Some(new)),
        };
        cases.push((path, old, new));
    }
    let commit = |dir: &std::path::Path, msg: &str| {
        git(dir, &["add", "-A"]);
        git(
            dir,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@e",
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                msg,
            ],
        );
        git(dir, &["rev-parse", "HEAD"]).trim().to_string()
    };
    for (path, old, _) in &cases {
        if let Some(c) = old {
            fs::write(dir.join(path), c).unwrap();
        }
    }
    let a = commit(dir, "a");
    for (path, _, new) in &cases {
        match new {
            Some(c) => fs::write(dir.join(path), c).unwrap(),
            None => {
                let _ = fs::remove_file(dir.join(path));
            }
        }
    }
    let b = commit(dir, "b");
    let theirs = git(
        dir,
        &[
            "-c",
            "diff.renames=false",
            "-c",
            indent_cfg,
            "-c",
            alg_cfg,
            "-c",
            "core.abbrev=7",
            "diff",
            "--no-color",
            &a,
            &b,
        ],
    );
    let mut ours = Vec::new();
    for (path, old, new) in &cases {
        let o = old.as_ref().map(|c| side(c));
        let n = new.as_ref().map(|c| side(c));
        file_diff_opts(&mut ours, path.as_bytes(), o.as_ref(), n.as_ref(), opts);
    }
    let ours = String::from_utf8(ours).unwrap();
    if ours != theirs {
        let split = |s: &str| s.split("diff --git ").map(String::from).collect::<Vec<_>>();
        let (o, t) = (split(&ours), split(&theirs));
        for (x, y) in o.iter().zip(&t) {
            assert_eq!(x, y, "seed {seed} {opts:?}: first file that differs");
        }
        assert_eq!(o.len(), t.len(), "seed {seed}: file count");
    }
}

#[test]
fn file_diff_matches_git_byte_for_byte() {
    if !git_available() {
        return;
    }
    for seed in 1..=20u64 {
        run(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15), 200);
    }
}

#[test]
fn large_files_with_many_edits_match_git_where_its_heuristics_cut_in() {
    if !git_available() {
        return;
    }
    // Thousands of lines and up to two thousand edits: past XDL_HEUR_MIN_COST
    // (256) and the max-cost cut, where xdiff stops looking for a shortest edit.
    for seed in 1..=6u64 {
        run_sized(seed.wrapping_mul(0xD1B5_4A32_D192_ED03), 4, 6000, 2000);
    }
}

/// Numbered lines, each distinct, with adjacent pairs swapped at spaced
/// places. Every line is on both sides, so none is taken out before the
/// search (xdl_cleanup_records), and runs of more than twenty equal lines
/// lie between the swaps: what drives xdiff's snake heuristic and its cost
/// cut once the edit cost passes 256.
fn spaced(rng: &mut Rng, n: usize, gap: u64) -> (Vec<u8>, Vec<u8>) {
    let lines: Vec<String> = (0..n).map(|i| format!("line {i}\n")).collect();
    let mut order: Vec<usize> = (0..n).collect();
    let mut i = 0usize;
    while i + 1 < n {
        if rng.below(gap) == 0 {
            order.swap(i, i + 1);
            i += 2;
        } else {
            i += 1;
        }
    }
    let old = lines.concat().into_bytes();
    let new = order.iter().map(|&k| lines[k].as_str()).collect::<String>().into_bytes();
    (old, new)
}

#[test]
fn long_common_runs_between_many_edits_match_git() {
    if !git_available() {
        return;
    }
    for (seed, heuristic, histogram) in (1..=4u64)
        .flat_map(|s| [(s, false, false), (s, true, false), (s, false, true), (s, true, true)])
    {
        let mut rng = Rng(seed.wrapping_mul(0xA076_1D64_78BD_642F) | 1);
        let scratch = Scratch::new(&format!("diff_vs_git_spaced_{seed}_{heuristic}_{histogram}"));
        let dir = &scratch.path;
        git(dir, &["init", "--quiet", "-b", "main"]);
        let (old, new) = spaced(&mut rng, 40_000, 25);
        fs::write(dir.join("f"), &old).unwrap();
        git(dir, &["add", "-A"]);
        git(dir, &["-c", "user.name=t", "-c", "user.email=t@e", "commit", "--quiet", "-m", "a"]);
        fs::write(dir.join("f"), &new).unwrap();
        let theirs = git(
            dir,
            &[
                "-c",
                if heuristic { "diff.indentHeuristic=true" } else { "diff.indentHeuristic=false" },
                "-c",
                if histogram { "diff.algorithm=histogram" } else { "diff.algorithm=myers" },
                "-c",
                "core.abbrev=7",
                "diff",
                "--no-color",
            ],
        );
        let mut ours = Vec::new();
        file_diff_opts(
            &mut ours,
            b"f",
            Some(&side(&old)),
            Some(&side(&new)),
            DiffOptions { heuristic, histogram },
        );
        assert!(
            String::from_utf8(ours).unwrap() == theirs,
            "seed {seed} heuristic {heuristic} histogram {histogram}: output differs from git"
        );
    }
}
