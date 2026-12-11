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

use std::ffi::CString;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path};

const DIR: libc::c_int = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;

fn name(part: &std::ffi::OsStr) -> Option<CString> {
    CString::new(part.as_bytes()).ok()
}

/// Who a folder or file the installer creates in the home of a person belongs
/// to: that person (sudo SUDO_UID and SUDO_GID), not root.
pub type Owner = Option<(u32, u32)>;

/// Hand `fd` to `owner`, if any.
fn give(fd: &impl AsRawFd, owner: Owner) -> bool {
    let Some((uid, gid)) = owner else { return true };
    // SAFETY: `fd` is an open descriptor this process holds.
    unsafe { libc::fchown(fd.as_raw_fd(), uid, gid) == 0 }
}

/// The folder `path` names, opened without following a link anywhere along
/// it; made, a component at a time, where absent and `make` is given, for
/// whom it names: folders made for a person are theirs, mode 0700.
fn open_dir(path: &Path, make: Option<Owner>) -> Option<OwnedFd> {
    let root = CString::new("/").ok()?;
    // SAFETY: `root` is a NUL-terminated path; a negative result is checked
    // before the descriptor is owned.
    let fd = unsafe { libc::open(root.as_ptr(), DIR) };
    // SAFETY: `fd` was just returned by open and is owned by nothing else.
    let mut at = (fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) })?;
    for part in path.components() {
        let Component::Normal(part) = part else {
            if part == Component::RootDir {
                continue;
            }
            return None;
        };
        let part = name(part)?;
        // SAFETY: `at` is an open folder descriptor and `part` a
        // NUL-terminated single component.
        let mut next = unsafe { libc::openat(at.as_raw_fd(), part.as_ptr(), DIR) };
        let missing = std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOENT);
        if let (true, true, Some(owner)) = (next < 0, missing, make) {
            let mode = if owner.is_some() { 0o700 } else { 0o755 };
            // SAFETY: as above; mkdirat makes the component inside `at`.
            unsafe { libc::mkdirat(at.as_raw_fd(), part.as_ptr(), mode) };
            // SAFETY: as above.
            next = unsafe { libc::openat(at.as_raw_fd(), part.as_ptr(), DIR) };
            // SAFETY: `next`, when not negative, was just returned by openat.
            if next >= 0 && !give(&unsafe { std::os::fd::BorrowedFd::borrow_raw(next) }, owner) {
                // SAFETY: `next` is open and owned by nothing else.
                unsafe { libc::close(next) };
                return None;
            }
        }
        // SAFETY: `next` was just returned by openat and is owned by nothing else.
        at = (next >= 0).then(|| unsafe { OwnedFd::from_raw_fd(next) })?;
    }
    Some(at)
}

/// `path` folder, opened as `open_dir`, and its last component.
fn split(path: &Path) -> Option<(OwnedFd, CString)> {
    if !path.is_absolute() {
        return None;
    }
    Some((open_dir(path.parent()?, None)?, name(path.file_name()?)?))
}

fn open_in(dir: &OwnedFd, file: &CString, flags: libc::c_int, mode: libc::c_uint) -> Option<File> {
    let flags = flags | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: `dir` is an open folder descriptor and `file` a NUL-terminated
    // single component; a negative result is checked before ownership.
    let fd = unsafe { libc::openat(dir.as_raw_fd(), file.as_ptr(), flags, mode) };
    // SAFETY: `fd` was just returned by openat and is owned by nothing else.
    (fd >= 0).then(|| unsafe { File::from_raw_fd(fd) })
}

/// Whether `file` in `dir` is itself a link. A link put there after this
/// is only ever replaced by the rename, never written through.
fn is_link(dir: &OwnedFd, file: &CString) -> bool {
    // SAFETY: an all-zero stat is a valid value for fstatat to fill.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: `dir` is an open folder descriptor, `file` a NUL-terminated
    // single component and `st` a live stat to fill.
    let r = unsafe {
        libc::fstatat(dir.as_raw_fd(), file.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW)
    };
    r == 0 && (st.st_mode & libc::S_IFMT) == libc::S_IFLNK
}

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

#[cfg(target_os = "macos")]
fn mounted_from(dir: &OwnedFd) -> Option<String> {
    // SAFETY: an all-zero statfs is a valid value for fstatfs to fill.
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: `dir` is an open descriptor and `st` a live statfs to fill.
    if unsafe { libc::fstatfs(dir.as_raw_fd(), &mut st) } != 0 {
        return None;
    }
    let bytes: Vec<u8> =
        st.f_mntfromname.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8(bytes).ok()
}

/// Other systems name no mount source this way; the installer runs on
/// macOS, so a checked write elsewhere is refused.
#[cfg(not(target_os = "macos"))]
fn mounted_from(_dir: &OwnedFd) -> Option<String> {
    None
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

/// `path` opened to append, created if absent and then those of `owner`, never
/// through a link.
pub fn append(path: &Path, owner: Owner) -> Option<File> {
    let (dir, file) = split(path)?;
    let f = open_in(&dir, &file, libc::O_WRONLY | libc::O_CREAT | libc::O_APPEND, 0o644)?;
    give(&f, owner).then_some(f)
}
