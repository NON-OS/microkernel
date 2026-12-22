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

//! Renames over files and directories, and the times of a file.

/// The rules of rename(2) through std::fs::rename, and the times the store
/// stamps: modified moved by a write, created kept from the first one. A
/// temporary renamed over a file replaces it in one step, which is how cargo,
/// rustc and git write a file atomically.
pub(super) fn rename_and_mtime() -> Result<String, String> {
    use std::io::ErrorKind::{
        DirectoryNotEmpty, InvalidInput, IsADirectory, NotADirectory, NotFound,
    };
    use std::time::{Duration, SystemTime};
    let root = "/tmp/spawn_proof/ren";
    let _ = std::fs::remove_dir_all(root);
    let at = |name: &str| format!("{root}/{name}");
    let refused = |old: &str, new: &str, want: std::io::ErrorKind| -> Result<(), String> {
        match std::fs::rename(at(old), at(new)) {
            Err(e) if e.kind() == want => Ok(()),
            other => Err(format!("rename {old} -> {new}: {other:?}, not {want:?}")),
        }
    };
    std::fs::create_dir_all(at("d1")).map_err(|e| format!("mkdir: {e:?}"))?;
    std::fs::write(at("x"), b"old").map_err(|e| format!("write x: {e:?}"))?;
    std::fs::write(at("x.tmp"), b"new").map_err(|e| format!("write x.tmp: {e:?}"))?;
    std::fs::rename(at("x.tmp"), at("x")).map_err(|e| format!("rename over x: {e:?}"))?;
    if std::fs::read(at("x")).map_err(|e| format!("read x: {e:?}"))? != b"new" {
        return Err("x does not hold what was renamed over it".into());
    }
    if std::fs::metadata(at("x.tmp")).is_ok() {
        return Err("x.tmp is still there".into());
    }
    std::fs::write(at("d1/f"), b"f").map_err(|e| format!("write d1/f: {e:?}"))?;
    std::fs::rename(at("d1"), at("d2")).map_err(|e| format!("rename d1 -> d2: {e:?}"))?;
    if std::fs::read(at("d2/f")).ok().as_deref() != Some(&b"f"[..])
        || std::fs::metadata(at("d1")).is_ok()
    {
        return Err("d2/f missing or d1 left behind".into());
    }
    std::fs::create_dir_all(at("d3")).map_err(|e| format!("mkdir d3: {e:?}"))?;
    std::fs::write(at("d3/g"), b"g").map_err(|e| format!("write d3/g: {e:?}"))?;
    refused("d2", "d2/inner", InvalidInput)?;
    refused("d2", "d3", DirectoryNotEmpty)?;
    refused("x", "d3", IsADirectory)?;
    refused("d2", "x", NotADirectory)?;
    refused("x", "x/below", NotADirectory)?;
    refused("missing", "y", NotFound)?;
    std::fs::rename(at("x"), at("x")).map_err(|e| format!("rename x onto itself: {e:?}"))?;

    let meta = std::fs::metadata(at("x")).map_err(|e| format!("metadata: {e:?}"))?;
    let first = meta.modified().map_err(|e| format!("modified: {e:?}"))?;
    let now = SystemTime::now();
    let age = now.duration_since(first).unwrap_or(Duration::ZERO);
    if first > now + Duration::from_secs(1) || age > Duration::from_secs(60) {
        return Err(format!("modified {first:?} is not near now {now:?}"));
    }
    std::thread::sleep(Duration::from_millis(20));
    std::fs::write(at("x"), b"again").map_err(|e| format!("rewrite x: {e:?}"))?;
    let second = std::fs::metadata(at("x"))
        .and_then(|m| m.modified())
        .map_err(|e| format!("modified again: {e:?}"))?;
    if second <= first {
        return Err(format!("a write did not move modified: {first:?} then {second:?}"));
    }
    let born = meta.created().map_err(|e| format!("created: {e:?}"))?;
    meta.accessed().map_err(|e| format!("accessed: {e:?}"))?;
    let later = std::fs::metadata(at("x"))
        .and_then(|m| m.created())
        .map_err(|e| format!("created again: {e:?}"))?;
    if born > first || later != born {
        return Err(format!("created {born:?} then {later:?}, with modified {first:?}"));
    }
    std::fs::remove_dir_all(root).map_err(|e| format!("cleanup: {e:?}"))?;
    let step = second.duration_since(first).unwrap_or_default();
    Ok(format!("a temporary replaced its file; a tree moved; six refusals as rename(2) gives them; modified near now and moved {}ms by a write; created kept", step.as_millis()))
}
