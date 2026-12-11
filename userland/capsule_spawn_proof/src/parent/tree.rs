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

//! A large copy, and a directory tree listed with its kinds and sizes.

/// A store file larger than one store message, copied and read back.
pub(super) fn large_copy() -> Result<String, String> {
    let from = if std::fs::metadata("/capsules/std_tests.elf").is_ok() {
        "/capsules/std_tests.elf"
    } else {
        "/capsules/spawn_proof.elf"
    };
    let to = "/tmp/spawn_proof/copy.bin";
    let n = std::fs::copy(from, to).map_err(|e| format!("copy: {e:?}"))?;
    let back = std::fs::read(to).map_err(|e| format!("read back: {e:?}"))?;
    let orig = std::fs::read(from).map_err(|e| format!("read source: {e:?}"))?;
    let _ = std::fs::remove_file(to);
    if back == orig {
        Ok(format!("{n} bytes copied and read back equal"))
    } else {
        Err(format!("copied {n}, read back {} bytes that differ", back.len()))
    }
}

/// A tree with a sibling that shares its prefix: read_dir gives the
/// entries of the directory itself, by name, with full paths and real metadata, and
/// remove_dir_all takes the tree and leaves the sibling.
pub(super) fn dir_tree() -> Result<String, String> {
    let root = "/tmp/spawn_proof/tree";
    let sibling = "/tmp/spawn_proof/tree2";
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(sibling);
    std::fs::create_dir_all(format!("{root}/sub/deep")).map_err(|e| format!("mkdir: {e:?}"))?;
    std::fs::create_dir_all(sibling).map_err(|e| format!("mkdir sibling: {e:?}"))?;
    std::fs::write(format!("{root}/a.txt"), b"abc").map_err(|e| format!("write a.txt: {e:?}"))?;
    std::fs::write(format!("{root}/sub/deep/b.txt"), b"b")
        .map_err(|e| format!("write b.txt: {e:?}"))?;
    let mut seen: Vec<(String, String, bool, u64)> = Vec::new();
    for entry in std::fs::read_dir(root).map_err(|e| format!("read_dir: {e:?}"))? {
        let entry = entry.map_err(|e| format!("entry: {e:?}"))?;
        let meta = entry.metadata().map_err(|e| format!("metadata: {e:?}"))?;
        seen.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry.path().display().to_string(),
            meta.is_dir(),
            if meta.is_dir() { 0 } else { meta.len() },
        ));
    }
    seen.sort();
    let want = vec![
        ("a.txt".to_string(), format!("{root}/a.txt"), false, 3),
        ("sub".to_string(), format!("{root}/sub"), true, 0),
    ];
    if seen != want {
        return Err(format!("read_dir gave {seen:?}"));
    }
    std::fs::remove_dir_all(root).map_err(|e| format!("remove_dir_all: {e:?}"))?;
    if std::fs::metadata(root).is_ok() {
        return Err("the tree is still there".into());
    }
    if std::fs::metadata(sibling).is_err() {
        return Err("remove_dir_all took the sibling that shares its prefix".into());
    }
    let _ = std::fs::remove_dir_all(sibling);
    Ok("two entries with full paths and sizes; tree removed, sibling kept".into())
}
