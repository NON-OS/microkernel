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

//! Files read and written across threads, a program reading its own image, and a relative mkdir.

use std::io::Write;

/// A File opened on this thread, then written and sought on another; and one
/// opened on a thread that then ends, used after on this one. Each thread is
/// a pid of its own on NONOS, so this shows the file service takes a handle
/// from any thread of the process that opened it, and closes it only when
/// the process ends, not the thread: its reaper runs at most every 2 s, so
/// the check waits past that and asks once more before using the handle.
pub(super) fn cross_thread_file() -> Result<String, String> {
    use std::io::{Read, Seek, SeekFrom};
    let path = "/tmp/spawn_proof/cross_thread";
    let file = std::fs::File::create(path).map_err(|e| format!("create: {e}"))?;
    let worker = std::thread::spawn(move || -> Result<String, String> {
        let mut file = file;
        file.write_all(b"from the worker").map_err(|e| format!("write on another thread: {e}"))?;
        file.seek(SeekFrom::Start(0)).map_err(|e| format!("seek on another thread: {e}"))?;
        drop(file);
        let mut text = String::new();
        std::fs::File::open(path)
            .and_then(|mut f| f.read_to_string(&mut text))
            .map_err(|e| format!("reopen: {e}"))?;
        Ok(text)
    });
    let text = worker.join().map_err(|_| "worker panicked".to_string())??;
    if text != "from the worker" {
        return Err(format!("read back {text:?}"));
    }

    let opener = std::thread::spawn(move || {
        std::fs::File::create(path).map_err(|e| format!("create on a worker: {e}"))
    });
    let mut file = opener.join().map_err(|_| "opener panicked".to_string())??;
    std::thread::sleep(std::time::Duration::from_millis(2500));
    let _ = std::fs::metadata(path);
    file.write_all(b"after the opener ended")
        .map_err(|e| format!("write after the opener ended: {e}"))?;
    file.seek(SeekFrom::Start(0)).map_err(|e| format!("seek after the opener ended: {e}"))?;
    let mut back = String::new();
    file.read_to_string(&mut back).map_err(|e| format!("read after the opener ended: {e}"))?;
    drop(file);
    let _ = std::fs::remove_file(path);
    if back == "after the opener ended" {
        Ok("opened on main and used on a worker; opened on a worker and used on main after it ended and a reap".into())
    } else {
        Err(format!("read back {back:?} after the opener ended"))
    }
}

/// A spawned thread reads a large store file, as libtest does for each test
/// it starts: the image of std_tests when present, else the image of this program.
pub(super) fn thread_reads_program() -> Result<String, String> {
    let path = if std::fs::metadata("/capsules/std_tests.elf").is_ok() {
        "/capsules/std_tests.elf"
    } else {
        "/capsules/spawn_proof.elf"
    };
    let worker = std::thread::spawn(move || -> Result<String, String> {
        let len =
            std::fs::metadata(path).map(|m| m.len()).map_err(|e| format!("metadata: {e:?}"))?;
        let bytes = std::fs::read(path).map_err(|e| format!("read of {len} bytes: {e:?}"))?;
        Ok(format!("{path}: metadata {len} bytes, read {}", bytes.len()))
    });
    worker.join().map_err(|_| "worker panicked".to_string())?
}

/// A directory made, entered, and a directory made in it by a relative
/// name, each step named in a failure.
pub(super) fn relative_mkdir() -> Result<String, String> {
    let dir = "/tmp/spawn_proof/rel";
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("create_dir_all {dir}: {e:?}"))?;
    let meta = std::fs::metadata(dir).map_err(|e| format!("metadata {dir}: {e:?}"))?;
    if !meta.is_dir() {
        return Err(format!("{dir} is not a directory after creation"));
    }
    let before = std::env::current_dir().map_err(|e| format!("current_dir: {e:?}"))?;
    std::env::set_current_dir(dir).map_err(|e| format!("set_current_dir {dir}: {e:?}"))?;
    let made = std::fs::create_dir_all("bare").map_err(|e| format!("create_dir_all bare: {e:?}"));
    let seen = std::fs::metadata(format!("{dir}/bare")).map(|m| m.is_dir());
    let _ = std::env::set_current_dir(&before);
    made?;
    match seen {
        Ok(true) => Ok(format!("{dir}/bare made by a relative name")),
        other => Err(format!("{dir}/bare after creation: {other:?}")),
    }
}
