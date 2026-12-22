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

//! File permissions, times and locks through the store.

use std::fs::{File, TryLockError};
use std::time::{Duration, SystemTime};

/// Permissions, the modified time and advisory locks all go to the store and
/// come back as set. A lock is held against one open file, as flock(2) holds
/// it: a second open of the same file is refused while it is held and takes it
/// once it is let go, and shared locks sit beside each other.
pub(super) fn file_meta() -> Result<String, String> {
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
    let open =
        || File::options().read(true).write(true).open(path).map_err(|e| format!("open: {e:?}"));
    let (f, g) = (open()?, open()?);
    // A time the store keeps in whole milliseconds, well after it had a clock.
    let set = SystemTime::UNIX_EPOCH + Duration::from_millis(1_700_000_000_123);
    f.set_modified(set).map_err(|e| format!("set_modified: {e:?}"))?;
    let got = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .map_err(|e| format!("modified: {e:?}"))?;
    if got != set {
        return Err(format!("set_modified {set:?} read back as {got:?}"));
    }
    f.lock().map_err(|e| format!("lock: {e:?}"))?;
    match g.try_lock() {
        Err(TryLockError::WouldBlock) => {}
        other => return Err(format!("try_lock beside a held lock gave {other:?}")),
    }
    f.unlock().map_err(|e| format!("unlock: {e:?}"))?;
    g.try_lock().map_err(|e| format!("try_lock once let go: {e:?}"))?;
    g.unlock().map_err(|e| format!("unlock: {e:?}"))?;
    f.lock_shared().map_err(|e| format!("lock_shared: {e:?}"))?;
    g.try_lock_shared().map_err(|e| format!("a second shared lock: {e:?}"))?;
    drop((f, g));
    let _ = std::fs::remove_file(path);
    Ok("read-only set and cleared; modified set to the ms; an exclusive lock held \
        against a second open until let go; two shared locks"
        .into())
}
