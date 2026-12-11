// NONOS Operating System (AGPL-3.0-or-later)
//! The files of the installer, written as root (it runs under sudo) into the
//! invoking the Library of the user and onto the NONOS data volume, places another
//! user or program could have prepared. None follows a symbolic link: a
//! path with a link anywhere along it is refused, files are opened with
//! O_NOFOLLOW, and a write goes to a new file beside the target, created
//! exclusively, then renamed over it, so a link put there in between is
//! replaced, never written through.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// Whether `path` or any directory above it is a symbolic link.
pub fn has_link(path: &Path) -> bool {
    path.ancestors()
        .filter(|p| !p.as_os_str().is_empty())
        .any(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink()))
}

/// Make the directory `dir`, and those above it, refusing links.
pub fn make_dir(dir: &Path) -> bool {
    std::fs::create_dir_all(dir).is_ok() && !has_link(dir)
}

/// Replace `path` with `bytes`, mode 0755 when `exec` else 0644.
pub fn write(path: &Path, bytes: &[u8], exec: bool) -> bool {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else { return false };
    if has_link(path) {
        return false;
    }
    let fresh = dir.join(format!(".{}.{}.new", name.to_string_lossy(), std::process::id()));
    let mode = if exec { 0o755 } else { 0o644 };
    let made = OpenOptions::new()
        .write(true)
        .create_new(true)
        .custom_flags(libc_o_nofollow())
        .mode(mode)
        .open(&fresh)
        .and_then(|mut f| {
            f.write_all(bytes)?;
            f.set_permissions(std::fs::Permissions::from_mode(mode))?;
            f.sync_all()
        });
    let ok = made.is_ok() && std::fs::rename(&fresh, path).is_ok();
    if !ok {
        let _ = std::fs::remove_file(&fresh);
    }
    ok
}

/// The bytes of `path`, refusing a link.
pub fn read(path: &Path) -> Option<Vec<u8>> {
    if has_link(path) {
        return None;
    }
    let mut out = Vec::new();
    open_read(path)?.read_to_end(&mut out).ok()?;
    Some(out)
}

fn open_read(path: &Path) -> Option<File> {
    OpenOptions::new().read(true).custom_flags(libc_o_nofollow()).open(path).ok()
}

/// `path` opened to append, created if absent, refusing a link.
pub fn append(path: &Path) -> Option<File> {
    if has_link(path) {
        return None;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .custom_flags(libc_o_nofollow())
        .mode(0o644)
        .open(path)
        .ok()
}

/// O_NOFOLLOW, from the fcntl.h of the platform: 0x100 on macOS, 0o400000 on
/// Linux, where the tests run.
const fn libc_o_nofollow() -> i32 {
    if cfg!(target_os = "macos") {
        0x0100
    } else {
        0o400000
    }
}
