// NONOS Operating System (AGPL-3.0-or-later)
//! The files of the installer, written as root (it runs under sudo) into the
//! invoking the Library of the user and onto the NONOS data volume, places another
//! user or program could have prepared. None follows a symbolic link, and
//! no check races its use: every path is walked from `/` one component at a
//! time with openat(O_NOFOLLOW | O_DIRECTORY), each step relative to the
//! folder descriptor the last one opened, and the file is then created,
//! read or renamed relative to the last. A link anywhere on the path fails
//! that step. A write goes to a new file created exclusively beside the
//! target and renamed over it.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

pub use crate::files_at::Owner;
use crate::files_at::{give, is_link, mounted_from, name, open_dir, open_in, split};

/// Make the folder `dir`, and those above it, never through a link; those
/// made are `owner`, mode 0700, when given.
pub fn make_dir(dir: &Path, owner: Owner) -> bool {
    dir.is_absolute() && open_dir(dir, Some(owner)).is_some()
}

/// Replace `path` with `bytes`, mode 0755 when `exec` else 0644, the file
/// `owner` when given.
pub fn write(path: &Path, bytes: &[u8], exec: bool, owner: Owner) -> bool {
    write_in(path, bytes, if exec { 0o755 } else { 0o644 }, None, owner)
}

/// Replace `path` with `bytes` readable and writable by this process user
/// alone (0600), its folder made, where missing, theirs alone (0700). Run
/// as root, as the installer is: root copy of the install record.
pub fn write_private(path: &Path, bytes: &[u8]) -> bool {
    // SAFETY: geteuid and getegid only read the ids of this process.
    let me = Some(unsafe { (libc::geteuid(), libc::getegid()) });
    path.parent().is_some_and(|dir| make_dir(dir, me)) && write_in(path, bytes, 0o600, None, None)
}

/// As `write`, only if the folder, as held open, is on the volume
/// `/dev/<device>` (fstatfs f_mntfromname): a mount put in its place
/// between choosing the volume and writing is refused.
pub fn write_on(device: &str, path: &Path, bytes: &[u8], exec: bool) -> bool {
    write_in(path, bytes, if exec { 0o755 } else { 0o644 }, Some(device), None)
}

fn write_in(path: &Path, bytes: &[u8], mode: u32, device: Option<&str>, owner: Owner) -> bool {
    let Some((dir, file)) = split(path) else { return false };
    if let Some(device) = device {
        if mounted_from(&dir).as_deref() != Some(format!("/dev/{device}").as_str()) {
            return false;
        }
    }
    if is_link(&dir, &file) {
        return false;
    }
    let Some(fresh) =
        name(format!(".{}.{}.new", file.to_string_lossy(), std::process::id()).as_ref())
    else {
        return false;
    };
    let flags = libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL;
    // sync_all is fcntl(F_FULLFSYNC) on macOS (Rust std), through to the
    // SSD rather than its cache.
    let made = open_in(&dir, &fresh, flags, mode).is_some_and(|mut f| {
        f.write_all(bytes).is_ok()
            && f.set_permissions(std::fs::Permissions::from_mode(mode)).is_ok()
            && give(&f, owner)
            && f.sync_all().is_ok()
    });
    // SAFETY: both names are NUL-terminated single components inside `dir`.
    let moved = made
        && unsafe {
            libc::renameat(dir.as_raw_fd(), fresh.as_ptr(), dir.as_raw_fd(), file.as_ptr())
        } == 0;
    if !moved {
        // SAFETY: as above; removes only the new file, never the target.
        unsafe { libc::unlinkat(dir.as_raw_fd(), fresh.as_ptr(), 0) };
        return false;
    }
    // The rename itself to the disk, so the new name survives a power loss.
    // SAFETY: `dir` is an open folder descriptor.
    unsafe { libc::fsync(dir.as_raw_fd()) == 0 }
}

/// The bytes of `path`, never through a link.
pub fn read(path: &Path) -> Option<Vec<u8>> {
    let (dir, file) = split(path)?;
    let mut out = Vec::new();
    open_in(&dir, &file, libc::O_RDONLY, 0)?.read_to_end(&mut out).ok()?;
    Some(out)
}

/// As `read`, only a regular file of at most `most` bytes: no more than
/// that is read, whatever the file grows to.
pub fn read_at_most(path: &Path, most: usize) -> Option<Vec<u8>> {
    let (dir, file) = split(path)?;
    // A pipe put there is opened without waiting for its writer, then refused.
    let f = open_in(&dir, &file, libc::O_RDONLY | libc::O_NONBLOCK, 0)?;
    f.metadata().ok().filter(|m| m.is_file())?;
    let mut out = Vec::new();
    f.take(most as u64 + 1).read_to_end(&mut out).ok()?;
    (out.len() <= most).then_some(out)
}

/// `path` opened to append, never through a symbolic link. A file this
/// run creates (O_EXCL) is given to `owner`. One already there is used
/// only if it is a regular file with one name, already `owner` (this
//those of / process, with no owner): a hard link the person made to a file of
//those of / root, such as /private/etc/sudoers, is refused, never written or
/// given away.
pub fn append(path: &Path, owner: Owner) -> Option<File> {
    let (dir, file) = split(path)?;
    let flags = libc::O_WRONLY | libc::O_APPEND;
    if let Some(f) = open_in(&dir, &file, flags | libc::O_CREAT | libc::O_EXCL, 0o644) {
        return give(&f, owner).then_some(f);
    }
    let f = open_in(&dir, &file, flags, 0)?;
    let m = f.metadata().ok()?;
    // SAFETY: geteuid and getegid only read the ids of this process.
    let (uid, _) = owner.unwrap_or_else(|| unsafe { (libc::geteuid(), libc::getegid()) });
    (m.file_type().is_file() && m.nlink() == 1 && m.uid() == uid).then_some(f)
}
