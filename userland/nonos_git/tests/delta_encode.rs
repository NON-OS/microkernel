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
//! The delta encoder: every delta it makes rebuilds its target through
//! `apply`, whatever the shapes of the two; it keeps to the size it is given;
//! a small edit costs a small delta; and git's own index-pack reads its
//! deltas, inside a pack and against a base only the receiver holds.

mod common;

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use common::{git, git_available, Scratch};
use nonos_git::{apply_delta, encode_delta, frame, write_pack_entries, ObjectKind, PackEntry};

/// Bytes from a fixed xorshift, so a failure reproduces.
fn noise(seed: u64, n: usize) -> Vec<u8> {
    let mut x = seed | 1;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

fn round_trip(base: &[u8], target: &[u8]) -> Vec<u8> {
    let delta = encode_delta(base, target, usize::MAX).expect("no bound");
    assert_eq!(apply_delta(base, &delta).expect("applies"), target);
    delta
}

#[test]
fn every_shape_of_pair_rebuilds_its_target() {
    let text: Vec<u8> = (0..4000).flat_map(|i| format!("line {i}\n").into_bytes()).collect();
    let mut middle = text.clone();
    middle.splice(20_000..20_010, b"CHANGED".iter().copied());
    let mut swapped = text[text.len() / 2..].to_vec();
    swapped.extend_from_slice(&text[..text.len() / 2]);
    let cases: Vec<(Vec<u8>, Vec<u8>)> = vec![
        (vec![], vec![]),
        (vec![], b"new".to_vec()),
        (b"old".to_vec(), vec![]),
        (text.clone(), text.clone()),
        (text.clone(), [b"head\n".as_slice(), &text].concat()),
        (text.clone(), [text.as_slice(), b"tail\n"].concat()),
        (text.clone(), middle),
        (text.clone(), swapped),
        (noise(1, 50_000), noise(2, 50_000)),
        (noise(3, 15), noise(3, 15)),
        (vec![0; 300_000], vec![0; 300_001]),
        (b"ab".repeat(10_000), b"ba".repeat(10_001)),
    ];
    for (base, target) in &cases {
        round_trip(base, target);
    }
}

#[test]
fn copies_past_one_instructions_reach_and_offsets_past_three_bytes_are_written() {
    // A run longer than 0x10000 is split into copies; a base past 16 MiB
    // needs the fourth offset byte.
    let base = noise(7, (1 << 24) + 300_000);
    let target = base[(1 << 24) + 1000..].to_vec();
    let delta = round_trip(&base, &target);
    assert!(delta.len() < 100, "{} bytes", delta.len());
    let long = noise(8, 0x3_0000);
    round_trip(&long, &long);
}

#[test]
fn the_bound_is_kept_and_a_small_edit_is_a_small_delta() {
    let base: Vec<u8> = (0..20_000).flat_map(|i| format!("{i:08}\n").into_bytes()).collect();
    let mut target = base.clone();
    target[90_000] = b'X';
    let delta = round_trip(&base, &target);
    assert!(delta.len() < 64, "{} bytes for a one-byte edit", delta.len());
    assert_eq!(encode_delta(&base, &target, delta.len()), Some(delta.clone()));
    assert_eq!(encode_delta(&base, &target, delta.len() - 1), None);
    // Unrelated bytes cost about the target: refused under half of it.
    let other = noise(9, 10_000);
    assert_eq!(encode_delta(&noise(10, 10_000), &other, other.len() / 2), None);
}

fn index_pack(repo: &std::path::Path, pack: &[u8], thin: bool) -> String {
    let mut args = vec!["index-pack", "--stdin", "--strict"];
    if thin {
        args.push("--fix-thin");
    }
    let mut child = Command::new("git")
        .current_dir(repo)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(pack).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "index-pack: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn git_reads_our_deltas_in_a_pack_and_against_a_base_it_already_holds() {
    if !git_available() {
        return;
    }
    let scratch = Scratch::new("delta_encode_git");
    let base: Vec<u8> = (0..3000).flat_map(|i| format!("row {i}\n").into_bytes()).collect();
    let mut target = base.clone();
    target.splice(5000..5000, b"inserted\n".iter().copied());
    let base_id = frame(ObjectKind::Blob, &base).1;
    let target_id = frame(ObjectKind::Blob, &target).1;
    let delta = encode_delta(&base, &target, target.len() / 2).expect("small");

    // Base and delta in one pack, into an empty repository.
    let full = scratch.path.join("full");
    fs::create_dir_all(&full).unwrap();
    git(&full, &["init", "--quiet", "--bare"]);
    let pack = write_pack_entries(&[
        PackEntry::Whole(ObjectKind::Blob, base.clone()),
        PackEntry::RefDelta { base: base_id, delta: delta.clone() },
    ]);
    index_pack(&full, &pack, false);
    assert_eq!(git(&full, &["cat-file", "blob", &target_id.to_hex()]).as_bytes(), &target[..]);

    // Thin: only the delta; the receiver holds the base.
    let thin = scratch.path.join("thin");
    fs::create_dir_all(&thin).unwrap();
    git(&thin, &["init", "--quiet", "--bare"]);
    fs::write(scratch.path.join("base.txt"), &base).unwrap();
    let written =
        git(&thin, &["hash-object", "-w", scratch.path.join("base.txt").to_str().unwrap()]);
    assert_eq!(written.trim(), base_id.to_hex());
    let pack = write_pack_entries(&[PackEntry::RefDelta { base: base_id, delta }]);
    index_pack(&thin, &pack, true);
    assert_eq!(git(&thin, &["cat-file", "blob", &target_id.to_hex()]).as_bytes(), &target[..]);
    git(&thin, &["fsck", "--strict"]);
}
