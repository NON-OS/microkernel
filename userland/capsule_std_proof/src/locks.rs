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

//! Advisory locks and duplicated handles. Two handles share a lock, an
//! exclusive one keeps both out, a blocked lock waits until the holder lets
//! go, and closing a handle lets its lock go. A duplicate shares its
//! the offset of original, as dup(2) does, and outlives it.

use std::fs::{self, File, TryLockError};
use std::io::{Read, Seek, SeekFrom};
use std::thread;
use std::time::{Duration, Instant};

const PATH: &str = "/tmp/std_proof.locks";

pub fn prove() -> Result<String, String> {
    fs::write(PATH, b"0123456789").map_err(|e| format!("write: {e}"))?;
    let open = || File::open(PATH).map_err(|e| format!("open: {e}"));
    let (a, b) = (open()?, open()?);
    a.lock_shared().map_err(|e| format!("a shared: {e}"))?;
    b.try_lock_shared().map_err(|e| format!("b shared beside a: {e}"))?;
    match a.try_lock() {
        Err(TryLockError::WouldBlock) => {}
        other => return Err(format!("a exclusive while b shares: {other:?}")),
    }
    b.unlock().map_err(|e| format!("b unlock: {e}"))?;
    a.try_lock().map_err(|e| format!("a exclusive alone: {e}"))?;
    let waited = thread::spawn(move || {
        let began = Instant::now();
        b.lock().map(|()| began.elapsed()).map_err(|e| e.to_string())
    });
    thread::sleep(Duration::from_millis(50));
    drop(a);
    let took = waited.join().map_err(|_| "waiter panicked".to_string())??;
    if took < Duration::from_millis(40) {
        return Err(format!("b took the lock after {took:?}, before a let go"));
    }
    duplicate()?;
    fs::remove_file(PATH).map_err(|e| format!("remove: {e}"))?;
    Ok(format!("shared, exclusive, a wait of {}ms, close and duplicate", took.as_millis()))
}

fn duplicate() -> Result<(), String> {
    let mut first = File::open(PATH).map_err(|e| format!("open: {e}"))?;
    let mut copy = first.try_clone().map_err(|e| format!("try_clone: {e}"))?;
    first.seek(SeekFrom::Start(4)).map_err(|e| format!("seek: {e}"))?;
    drop(first);
    let mut rest = String::new();
    copy.read_to_string(&mut rest).map_err(|e| format!("read the copy: {e}"))?;
    if rest != "456789" {
        return Err(format!("the copy read {rest:?} after its original sought to 4"));
    }
    Ok(())
}
