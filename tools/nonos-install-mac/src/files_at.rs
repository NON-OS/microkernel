// NONOS Operating System (AGPL-3.0-or-later)
//! The steps files.rs is built from: a path walked from `/` one component
//! at a time with openat(O_NOFOLLOW | O_DIRECTORY), each relative to the
//! folder descriptor the last opened, so no link on the path is followed
//! and no check races its use; the file then opened, checked or given to
//! its owner relative to that last folder; and the volume a folder is on.

use std::ffi::CString;
use std::fs::File;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path};

const DIR: libc::c_int = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;

pub(crate) fn name(part: &std::ffi::OsStr) -> Option<CString> {
    CString::new(part.as_bytes()).ok()
}

/// Who a folder or file the installer creates in the home of a person belongs
/// to: that person (sudo SUDO_UID and SUDO_GID), not root.
pub type Owner = Option<(u32, u32)>;

/// Hand `fd` to `owner`, if any.
pub(crate) fn give(fd: &impl AsRawFd, owner: Owner) -> bool {
    let Some((uid, gid)) = owner else { return true };
    // SAFETY: `fd` is an open descriptor this process holds.
    unsafe { libc::fchown(fd.as_raw_fd(), uid, gid) == 0 }
}

#[cfg(test)]
thread_local! {
    /// In the tests, the folder the walks of this thread start from in place of
    /// `/`: a model of a machine root, links and all.
    pub static ROOT: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// Where every walk starts: `/` (in the tests, this thread model root).
fn root() -> Option<CString> {
    #[cfg(test)]
    if let Some(r) = ROOT.with(|r| r.borrow().clone()) {
        return CString::new(r.as_os_str().as_bytes()).ok();
    }
    CString::new("/").ok()
}

/// The folder `path` names, opened without following a link anywhere along
/// it; made, a component at a time, where absent and `make` is given, for
/// whom it names: folders made for a person are theirs, mode 0700.
pub(crate) fn open_dir(path: &Path, make: Option<Owner>) -> Option<OwnedFd> {
    let root = root()?;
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
pub(crate) fn split(path: &Path) -> Option<(OwnedFd, CString)> {
    if !path.is_absolute() {
        return None;
    }
    Some((open_dir(path.parent()?, None)?, name(path.file_name()?)?))
}

pub(crate) fn open_in(dir: &OwnedFd, file: &CString, flags: libc::c_int, mode: libc::c_uint) -> Option<File> {
    let flags = flags | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: `dir` is an open folder descriptor and `file` a NUL-terminated
    // single component; a negative result is checked before ownership.
    let fd = unsafe { libc::openat(dir.as_raw_fd(), file.as_ptr(), flags, mode) };
    // SAFETY: `fd` was just returned by openat and is owned by nothing else.
    (fd >= 0).then(|| unsafe { File::from_raw_fd(fd) })
}

/// Whether `file` in `dir` is itself a link. A link put there after this
/// is only ever replaced by the rename, never written through.
pub(crate) fn is_link(dir: &OwnedFd, file: &CString) -> bool {
    // SAFETY: an all-zero stat is a valid value for fstatat to fill.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: `dir` is an open folder descriptor, `file` a NUL-terminated
    // single component and `st` a live stat to fill.
    let r = unsafe {
        libc::fstatat(dir.as_raw_fd(), file.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW)
    };
    r == 0 && (st.st_mode & libc::S_IFMT) == libc::S_IFLNK
}

#[cfg(target_os = "macos")]
pub(crate) fn mounted_from(dir: &OwnedFd) -> Option<String> {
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
pub(crate) fn mounted_from(_dir: &OwnedFd) -> Option<String> {
    None
}
