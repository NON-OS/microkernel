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

//! The image and its verdicts, read over every kernel source as it stands:
//! the digest is taken in `capsule_attest/image/measured.rs` alone, a
//! `MeasuredImage` is made there and by the listed callers of `of`, each
//! over a copy the kernel owns, a verdict is made only by the checks over
//! an image, and the answer of `MkLocalVerify` makes none.

use std::fs;
use std::path::{Path, PathBuf};

pub(super) const IMAGE: &str = "security/capsule_attest/image/measured.rs";
pub(super) const SPAWN: &str = "kernel_core/process_spawn/capsule_spawn/";

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("src/ reads") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every kernel source, by its path under src/, with its text.
pub(super) fn tree() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    assert!(files.len() > 500, "the whole kernel tree is read: {}", files.len());
    let mut all: Vec<(String, String)> = files
        .iter()
        .map(|f| {
            let path = f.strip_prefix(&root).expect("under src").display().to_string();
            (path, fs::read_to_string(f).expect("a source reads"))
        })
        .collect();
    all.sort();
    all
}

/// Every kernel source naming `needle`, by its path under src/.
pub(super) fn naming(needle: &str) -> Vec<String> {
    tree().into_iter().filter(|(_, text)| text.contains(needle)).map(|(path, _)| path).collect()
}

pub(super) fn only(needle: &str, files: &[&str]) {
    let mut want: Vec<String> = files.iter().map(|f| (*f).to_string()).collect();
    want.sort();
    assert_eq!(naming(needle), want, "{needle}");
}

pub(super) fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    fs::read_to_string(root.join(path)).expect(path)
}

#[test]
fn the_digest_is_taken_in_image_rs_alone() {
    // The other `measure` functions are the benchmarks of sys/, timing loops.
    let calls: Vec<String> =
        naming("measure(").into_iter().filter(|f| !f.starts_with("sys/")).collect();
    assert_eq!(calls, [IMAGE], "a digest taken apart from its image");
    let image = read(IMAGE);
    assert!(image.contains("\nfn measure(elf: &[u8]) -> [u8; 32] {"), "measure is private");
    assert!(image.contains("Self { bytes, digest: measure(bytes) }"));
    only("capsule_attest::measure", &[]);
    assert!(!read("security/capsule_attest/mod.rs").contains("mod measure;"));
}

#[test]
fn an_image_is_made_in_image_rs_and_by_the_listed_callers_of_of() {
    // Its fields are seen under image/ alone: measured.rs fills them here,
    // staging.rs as staged_tests.rs reads it.
    only("MeasuredImage {", &[]);
    only("Self { bytes, digest", &[IMAGE]);
    let fields = "    pub(super) bytes: &'a [u8],\n    pub(super) digest: [u8; 32],\n}";
    assert!(read(IMAGE).contains(fields));
    assert!(read("security/capsule_attest/image.rs").contains("\nmod measured;\n"));
    only(
        "MeasuredImage::of(",
        &[
            &format!("{SPAWN}runner/verified.rs"),
            &format!("{SPAWN}from_vfs/load/local_child.rs"),
            &format!("{SPAWN}from_vfs/load/release_child.rs"),
            &format!("{SPAWN}from_vfs/load/copy_child.rs"),
            &format!("{SPAWN}from_vfs/load/tool_child.rs"),
            "syscall/microkernel/capsule_verify/verify.rs",
            "userspace/capsule_install/identity.rs",
            "userspace/attest_refusal/attack_line.rs",
        ],
    );
}

#[test]
fn the_answer_of_local_verify_makes_no_verdict() {
    let local = "syscall/microkernel/local_verify.rs";
    only("answer_digest(", &["security/capsule_attest/verify.rs", local]);
    assert!(read(local).contains("match answer_digest(&trailer, &digest, caps) {"));
    assert!(read("security/capsule_attest/verify.rs")
        .contains("digest: &[u8; 32],\n    granted_caps: u64,\n) -> Result<(), AttestError> {"));
}
