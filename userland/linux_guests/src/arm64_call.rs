// NONOS Operating System (AGPL-3.0-or-later)
//! The call of a guest, named by its x86_64 number, as arm64 makes it. Most
//! calls are the same kernel entry under another number (arm64_nr.rs). The
//! legacy calls arm64 never had are made from the forms that replaced them,
//! with the same meaning: open is openat from the working directory, fork
//! is clone with SIGCHLD and nothing shared, symlink and rename are their
//! *at forms from the working directory, and poll is ppoll with the
//! timeout in a timespec and no mask. The flags of an open are given in x86_64
//! values, and four bits sit elsewhere on arm64, so they are moved.

use core::arch::asm;

use crate::sys::AT_FDCWD;

const OPEN: u64 = 2;
const X86_OPENAT: u64 = 257;
const POLL: u64 = 7;
const FORK: u64 = 57;
const RENAME: u64 = 82;
const SYMLINK: u64 = 88;

const OPENAT: u64 = 56;
const SYMLINKAT: u64 = 36;
const RENAMEAT: u64 = 38;
const PPOLL: u64 = 73;
const CLONE: u64 = 220;
const SIGCHLD: u64 = 17;

/// The arm64 number and arguments of x86_64 call `nr` with `a`, or None.
/// The timespec of a poll lives in a static, which is enough: a guest probe makes
/// one call at a time.
pub fn form(nr: u64, a: [u64; 6]) -> Option<(u64, [u64; 6])> {
    let cwd = AT_FDCWD as u64;
    Some(match nr {
        OPEN => (OPENAT, [cwd, a[0], open_flags(a[1]), a[2], 0, 0]),
        X86_OPENAT => (OPENAT, [a[0], a[1], open_flags(a[2]), a[3], 0, 0]),
        FORK => (CLONE, [SIGCHLD, 0, 0, 0, 0, 0]),
        SYMLINK => (SYMLINKAT, [a[0], cwd, a[1], 0, 0, 0]),
        RENAME => (RENAMEAT, [cwd, a[0], cwd, a[1], 0, 0]),
        POLL => (PPOLL, [a[0], a[1], timeout(a[2]), 0, 8, 0]),
        _ => (crate::arm64_nr::from_x86_64(nr)?, a),
    })
}

/// the open flags of x86_64 in the values of arm64: O_DIRECT, O_LARGEFILE,
/// O_DIRECTORY and O_NOFOLLOW are numbered differently; the rest agree.
pub fn open_flags(x86: u64) -> u64 {
    const MOVED: [(u64, u64); 4] = [
        (0o040000, 0o200000), // O_DIRECT
        (0o100000, 0o400000), // O_LARGEFILE
        (0o200000, 0o040000), // O_DIRECTORY
        (0o400000, 0o100000), // O_NOFOLLOW
    ];
    let mask = MOVED.iter().fold(0, |m, (x, _)| m | x);
    MOVED.iter().fold(x86 & !mask, |f, (x, a)| if x86 & x != 0 { f | a } else { f })
}

static mut TIMEOUT: [i64; 2] = [0; 2];

/// poll milliseconds as the timespec of the ppoll: a negative timeout waits for
/// ever, which ppoll says with a null pointer.
fn timeout(ms: u64) -> u64 {
    let ms = ms as i64;
    if ms < 0 {
        return 0;
    }
    // SAFETY: guests are single-threaded where they poll, and the timespec
    // is read by the call this returns into before any other is made.
    unsafe {
        TIMEOUT = [ms / 1000, (ms % 1000) * 1_000_000];
        core::ptr::addr_of!(TIMEOUT) as u64
    }
}

/// `svc #0` with the number in x8 and the arguments in x0 to x5.
pub fn svc(nr: u64, a: [u64; 6]) -> i64 {
    let ret: i64;
    // SAFETY: svc returns in x0 and preserves every other register. Pointers
    // in `a` are those of the caller; a bad one is what a probe is for.
    unsafe {
        asm!(
            "svc #0",
            inlateout("x0") a[0] as i64 => ret,
            in("x1") a[1], in("x2") a[2], in("x3") a[3], in("x4") a[4], in("x5") a[5],
            in("x8") nr,
            options(nostack),
        );
    }
    ret
}
