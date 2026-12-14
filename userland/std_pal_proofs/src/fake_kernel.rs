// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel the start of a program by std runs on here, in place of the
//! trap of pal/nonos/trap.rs: MkGetPid, MkCapCheck, MkFileRoot, MkLocalSign
//! and MkProcSpawn answered as a test sets them, every call kept by number
//! and every request by what it carried. One kernel a test thread.

use std::cell::RefCell;

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

pub const MGPD: i64 = tag4(b"MGPD");
pub const MCCK: i64 = tag4(b"MCCK");
pub const MFRT: i64 = tag4(b"MFRT");
pub const MLSG: i64 = tag4(b"MLSG");
pub const MSPN: i64 = tag4(b"MSPN");

/// What MkProcSpawn was asked: the reserved word, the caps and the files.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sent {
    pub word: u32,
    pub caps: u64,
    pub elf: Vec<u8>,
    pub cert: Vec<u8>,
    pub manifest: Vec<u8>,
    pub trailer: Vec<u8>,
    pub args: Vec<u8>,
}

/// The answers: the pid, the caps held, MkFileRoot of that pid with an
/// empty buffer, the tag MkLocalSign mints and the MkProcSpawn answer.
#[derive(Default)]
pub struct Kernel {
    pub pid: i64,
    pub held: u64,
    pub root: i64,
    pub tag: Vec<u8>,
    pub answer: i64,
    pub calls: Vec<i64>,
    pub sent: Vec<Sent>,
}

thread_local! {
    static KERNEL: RefCell<Kernel> = RefCell::new(Kernel::default());
}

/// The kernel of this thread, from now on.
pub fn set(k: Kernel) {
    KERNEL.with(|c| *c.borrow_mut() = k);
}

/// The kernel of this thread, with what it was asked.
pub fn take() -> Kernel {
    KERNEL.with(RefCell::take)
}

/// The request of MkProcSpawn (calls.rs SpawnRequest): the elf, cert,
/// manifest and trailer pointers, the caps, the args pointer, then the five
/// lengths in that order and the reserved word.
#[repr(C)]
struct Request {
    ptr: [u64; 6],
    len: [u32; 6],
}

/// # Safety
/// `len` bytes at `ptr` are readable.
unsafe fn bytes(ptr: u64, len: u32) -> Vec<u8> {
    if len == 0 {
        return Vec::new();
    }
    // SAFETY: the caller holds `len` bytes at `ptr` readable.
    unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
}

/// The answer to call `n`, as the kernel of this thread gives it.
///
/// # Safety
/// For MkProcSpawn `a1` points at a request whose buffers are readable for
/// their lengths; for MkLocalSign `a1` is readable for `a2` bytes and, when
/// not 0, `a4` writable for `a5`.
pub unsafe fn trap(n: i64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, _a6: u64) -> i64 {
    KERNEL.with(|c| {
        let mut k = c.borrow_mut();
        k.calls.push(n);
        let pid = a1 as i64 == k.pid;
        match n {
            MGPD => k.pid,
            MCCK => i64::from(pid && (k.held & a2) == a2),
            MFRT if pid && a2 == 0 && a3 == 0 => k.root,
            MLSG if a4 == 0 => k.tag.len() as i64,
            MLSG => {
                let n = k.tag.len().min(a5 as usize);
                // SAFETY: the caller holds `a5` bytes at `a4` writable.
                unsafe { std::ptr::copy_nonoverlapping(k.tag.as_ptr(), a4 as *mut u8, n) };
                n as i64
            }
            MSPN => {
                // SAFETY: the caller passes a request it owns for the call.
                let r = unsafe { &*(a1 as *const Request) };
                // SAFETY: each buffer of the request is readable for its length.
                let file = |p: usize, l: usize| unsafe { bytes(r.ptr[p], r.len[l]) };
                let (elf, cert, manifest) = (file(0, 0), file(1, 1), file(2, 2));
                let (trailer, args) = (file(3, 3), file(5, 4));
                let sent =
                    Sent { word: r.len[5], caps: r.ptr[4], elf, cert, manifest, trailer, args };
                k.sent.push(sent);
                k.answer
            }
            _ => -22,
        }
    })
}
