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

//! Exclusive create, and file metadata through the store.

/// File::create_new against itself: on a name that exists it is
/// AlreadyExists, and of eight threads racing to create one name, exactly
/// one succeeds, every round. A create that checked first and created after
/// could let two through.
pub(super) fn create_new_exclusive() -> Result<String, String> {
    use std::io::ErrorKind::AlreadyExists;
    use std::sync::{Arc, Barrier};
    let dir = "/tmp/spawn_proof/excl";
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("mkdir: {e:?}"))?;
    let taken = format!("{dir}/taken");
    std::fs::write(&taken, b"x").map_err(|e| format!("write: {e:?}"))?;
    match std::fs::File::create_new(&taken) {
        Err(e) if e.kind() == AlreadyExists => {}
        other => return Err(format!("create_new on an existing file: {other:?}")),
    }
    const ROUNDS: usize = 40;
    const THREADS: usize = 8;
    for round in 0..ROUNDS {
        let name = Arc::new(format!("{dir}/race{round}"));
        let start = Arc::new(Barrier::new(THREADS));
        let racers: Vec<_> = (0..THREADS)
            .map(|_| {
                let (name, start) = (Arc::clone(&name), Arc::clone(&start));
                std::thread::spawn(move || {
                    start.wait();
                    match std::fs::File::create_new(name.as_str()) {
                        Ok(_) => Ok(true),
                        Err(e) if e.kind() == AlreadyExists => Ok(false),
                        Err(e) => Err(format!("{e:?}")),
                    }
                })
            })
            .collect();
        let mut won = 0;
        for r in racers {
            if r.join().map_err(|_| "racer panicked".to_string())?? {
                won += 1;
            }
        }
        if won != 1 {
            return Err(format!("round {round}: {won} of {THREADS} create_new calls succeeded"));
        }
    }
    std::fs::remove_dir_all(dir).map_err(|e| format!("cleanup: {e:?}"))?;
    Ok(format!("AlreadyExists on a taken name; one winner of {THREADS} in each of {ROUNDS} races"))
}

/// Permissions go to the store and come back; file times and locks, which the
/// store does not have, answer Unsupported rather than a silent success.
pub(super) fn file_meta() -> Result<String, String> {
    use std::io::ErrorKind::Unsupported;
    let path = "/tmp/spawn_proof/meta";
    std::fs::write(path, b"x").map_err(|e| format!("write: {e:?}"))?;
    let readonly = |on: bool| -> Result<bool, String> {
        let mut p = std::fs::metadata(path).map_err(|e| format!("metadata: {e:?}"))?.permissions();
        p.set_readonly(on);
        std::fs::set_permissions(path, p).map_err(|e| format!("set_permissions({on}): {e:?}"))?;
        Ok(std::fs::metadata(path)
            .map_err(|e| format!("metadata: {e:?}"))?
            .permissions()
            .readonly())
    };
    if !readonly(true)? {
        return Err("read-only did not stick".into());
    }
    if readonly(false)? {
        return Err("writable did not stick".into());
    }
    let f = std::fs::File::options()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("open: {e:?}"))?;
    match f.set_modified(std::time::SystemTime::UNIX_EPOCH) {
        Err(e) if e.kind() == Unsupported => {}
        other => return Err(format!("set_modified gave {other:?}, not Unsupported")),
    }
    match f.lock() {
        Err(e) if e.kind() == Unsupported => {}
        other => return Err(format!("lock gave {other:?}, not Unsupported")),
    }
    match f.try_lock() {
        Err(std::fs::TryLockError::Error(e)) if e.kind() == Unsupported => {}
        other => return Err(format!("try_lock gave {other:?}, not Unsupported")),
    }
    drop(f);
    let _ = std::fs::remove_file(path);
    Ok("read-only set and cleared through the store; times and locks Unsupported".into())
}
