// NONOS std threads over the MTSP syscall. The kernel clones the current
// capsule address space handle into a fresh schedulable task, so a thread
// here is a task sharing memory and capabilities with its spawner. The
// spawn ABI carries only an entry point and a stack pointer, so the new
// stack carries two words, thread_start and the ThreadInit pointer, and the
// the trampoline of pal (thread_regs) calls the one with the other. Join polls
// MPAL (pid-alive) with a yield between probes; the kernel reaps a dead task
// from the process table within a timer tick, after which its user stack is
// provably untouched and can be unmapped. The stack of a detached thread is kept
// until a later spawn or join finds the thread gone. Each stack is its own
// mapping between two guard pages (MkMmap MAP_GUARDED).

use crate::ffi::CStr;
use crate::io;
use crate::num::NonZero;
use crate::thread::ThreadInit;
use crate::time::Duration;

const fn tag4(b: &[u8; 4]) -> i64 {
    (b[0] as i64) | ((b[1] as i64) << 8) | ((b[2] as i64) << 16) | ((b[3] as i64) << 24)
}

const N_MK_YIELD: i64 = tag4(b"MYLD");
const N_MK_TIME_MILLIS: i64 = tag4(b"MTMS");
const N_MK_THREAD_SPAWN: i64 = tag4(b"MTSP");
const N_MK_PID_ALIVE: i64 = tag4(b"MPAL");
const N_MK_EXIT: i64 = tag4(b"MEXT");
const N_MK_GETPID: i64 = tag4(b"MGPD");
const N_MK_PROC_STAT: i64 = tag4(b"MPST");
const N_MK_MMAP: i64 = tag4(b"MMAP");
const N_MK_MUNMAP: i64 = tag4(b"MUMP");
const N_MK_THREAD_NAME: i64 = tag4(b"MTNM");

// Read and write, and MAP_GUARDED: the kernel keeps an unmapped page on each
// side of the stack, so an overflow faults instead of running into whatever
// lies below it. The stack probes of Rust touch every page of a large frame, so
// no frame jumps the guard.
const STACK_FLAGS: u64 = 0x1 | 0x2 | 0x100;
const PAGE: usize = 4096;

/// A thread stack of `size` bytes (a page multiple), between guard pages.
fn map_stack(size: usize) -> Option<*mut u8> {
    // SAFETY: MMAP with no address maps fresh pages and touches no memory
    // of those of the caller.
    let r = unsafe { crate::sys::pal::trap::trap(N_MK_MMAP, 0, size as u64, STACK_FLAGS, 0, 0, 0) };
    (r > 0).then_some(r as *mut u8)
}

/// Give back a stack `map_stack` made, its guards with it.
///
/// # Safety
/// No thread may run on the stack any more.
unsafe fn unmap_stack(base: *mut u8, size: usize) {
    // SAFETY: those of the caller; MUMP of exactly the mapped range.
    let _ = unsafe { crate::sys::pal::trap::trap(N_MK_MUNMAP, base as u64, size as u64, 0, 0, 0, 0) };
}

pub const DEFAULT_MIN_STACK_SIZE: usize = 1 << 20;

fn raw_yield() {
    // SAFETY: MYLD takes no arguments and touches no memory.
    unsafe {
        crate::sys::pal::trap::trap(N_MK_YIELD, 0, 0, 0, 0, 0, 0);
    }
}

fn now_ms() -> u64 {
    let r: i64;
    // SAFETY: MTMS takes no arguments and returns the kernel clock.
    unsafe {
        r = crate::sys::pal::trap::trap(N_MK_TIME_MILLIS, 0, 0, 0, 0, 0, 0);
    }
    if r < 0 {
        0
    } else {
        r as u64
    }
}

fn pid_alive(tid: u32) -> bool {
    let r: i64;
    // SAFETY: MPAL takes a pid and answers 0 or 1.
    unsafe {
        r = crate::sys::pal::trap::trap(N_MK_PID_ALIVE, tid as u64, 0, 0, 0, 0, 0);
    }
    r == 1
}

fn thread_spawn(entry: u64, stack: u64) -> i64 {
    let r: i64;
    // SAFETY: MTSP takes (entry, stack) and answers the new tid or a
    // negative errno.
    unsafe {
        r = crate::sys::pal::trap::trap(N_MK_THREAD_SPAWN, entry, stack, 0, 0, 0, 0);
    }
    r
}

pub struct Thread {
    tid: u32,
    stack: *mut u8,
    stack_size: usize,
}

// SAFETY: the raw stack pointer is only dereferenced by the spawned thread;
// the handle just owns the allocation for the post-join free.
unsafe impl Send for Thread {}
// SAFETY: same reasoning; the handle itself never aliases the stack memory.
unsafe impl Sync for Thread {}

extern "C" fn thread_start(data: *mut ThreadInit) -> ! {
    // TLS first: everything below (current-thread setup, dtors) needs it.
    crate::sys::thread_local::key::init_tls();
    run_init(data);
    // SAFETY: init_tls ran on this thread and no thread-local access
    // happens after this call.
    unsafe { crate::sys::thread_local::key::destroy_tls() };
    // SAFETY: MEXT never returns; the kernel reaps this task.
    crate::sys::pal::trap::trap_exit(N_MK_EXIT, 0u64);
}

// Kept out of thread_start so no stack slot holding `init` state outlives
// the TLS teardown, where the compiler could otherwise reorder it.
#[inline(never)]
fn run_init(data: *mut ThreadInit) {
    // SAFETY: recreates the box leaked by `Thread::new`; the kernel spawn
    // succeeded, so this thread is the sole owner.
    let init = unsafe { Box::from_raw(data) };
    let rust_start = init.init();
    rust_start();
}

impl Thread {
    pub unsafe fn new(stack: usize, init: Box<ThreadInit>) -> io::Result<Thread> {
        sweep_detached();
        // Whole pages, so the stack meets its guard pages exactly; the top is
        // page aligned, which gives the sixteen bytes of the ABI and room above
        // the entry stack pointer for the two words the trampoline reads.
        let size = stack.max(DEFAULT_MIN_STACK_SIZE);
        let size = size
            .checked_add(PAGE - 1)
            .map(|s| s & !(PAGE - 1))
            .ok_or(io::const_error!(io::ErrorKind::InvalidInput, "bad stack size"))?;
        let Some(base) = map_stack(size) else {
            return Err(io::const_error!(io::ErrorKind::OutOfMemory, "thread stack allocation"));
        };
        let data = Box::into_raw(init);
        let top = base as u64 + size as u64;
        let entry_sp = top - 16;
        let start = thread_start as extern "C" fn(*mut ThreadInit) -> !;
        // SAFETY: top-16..top lies inside the fresh allocation; the spawned
        // thread reads each word once, the function at +0, its argument at +8.
        unsafe {
            (entry_sp as *mut u64).write(start as usize as u64);
            ((top - 8) as *mut u64).write((data as usize) as u64);
        }
        let entry = crate::sys::pal::thread_regs::thread_entry as *const () as usize as u64;
        let tid = thread_spawn(entry, entry_sp);
        if tid <= 0 {
            // The kernel refused the spawn, so the box was never consumed
            // and this thread still owns both allocations.
            unsafe {
                drop(Box::from_raw(data));
                unmap_stack(base, size);
            }
            return Err(io::const_error!(io::ErrorKind::Uncategorized, "thread spawn rejected"));
        }
        Ok(Thread { tid: tid as u32, stack: base, stack_size: size })
    }

    pub fn join(self) {
        while pid_alive(self.tid) {
            raw_yield();
        }
        // The task is gone from the process table, so nothing can execute
        // on this stack anymore.
        // SAFETY: the thread is gone, so nothing runs on the stack; it is
        // unmapped once, and `self` is forgotten so Drop does not park it.
        unsafe { unmap_stack(self.stack, self.stack_size) };
        crate::mem::forget(self);
        sweep_detached();
    }
}

impl Drop for Thread {
    fn drop(&mut self) {
        // A detached thread: its stack can go only once the thread is gone,
        // which nothing waits for. It is kept on a list, and each later
        // spawn or join frees the stacks of threads the kernel no longer
        // has. Leaked before, a program that detached threads in a loop lost
        // a megabyte of memory for each.
        let mut parked = DETACHED.lock().unwrap_or_else(|e| e.into_inner());
        parked.push(Parked { tid: self.tid, stack: self.stack, size: self.stack_size });
    }
}

struct Parked {
    tid: u32,
    stack: *mut u8,
    size: usize,
}

// SAFETY: a parked stack is touched only by the sweep below, under the lock.
unsafe impl Send for Parked {}

static DETACHED: crate::sync::Mutex<Vec<Parked>> = crate::sync::Mutex::new(Vec::new());

/// Free the stacks of detached threads that have ended. A tid the kernel
/// has given to someone else reads as alive, so a stack is only ever freed
/// late, never while its thread could still run on it.
fn sweep_detached() {
    let Ok(mut parked) = DETACHED.try_lock() else { return };
    parked.retain(|p| {
        if pid_alive(p.tid) {
            return true;
        }
        // SAFETY: the thread is gone from the process table, so nothing runs
        // on this stack; it leaves the list as it is unmapped, so once.
        unsafe { unmap_stack(p.stack, p.size) };
        false
    });
}

// The header of MkProcStat (src/syscall/microkernel/procstat_header.rs), read
// as little-endian words: the layout version is the high half of word 1
// (byte 12), the cores online the low half of word 16 (byte 128), there
// from version 4. Fields are only ever appended, so a newer kernel still
// answers here.
const PROC_STAT_CPUS_SINCE: u32 = 4;
// The MAX_CPUS of the kernel.
const MAX_CPUS: u32 = 256;

pub fn available_parallelism() -> io::Result<NonZero<usize>> {
    // MPST writes its header and one process entry, 320 bytes today; the
    // buffer leaves room for fields a later kernel appends.
    let mut buf = [0u64; 128];
    let r: i64;
    // SAFETY: MPST writes at most the header plus `max_entries` (1) entries
    // into the buffer named first, which is 1 KiB and writable.
    unsafe {
        r = crate::sys::pal::trap::trap(N_MK_PROC_STAT, buf.as_mut_ptr() as u64, 1u64, 0, 0, 0, 0);
    }
    let version = (buf[1] >> 32) as u32;
    // Any refusal or an answer out of range reads as one core, the honest
    // lower bound, so a caller always gets a count it can build on.
    let cpus = if r >= 0 && version >= PROC_STAT_CPUS_SINCE { buf[16] as u32 } else { 1 };
    let cpus = if (1..=MAX_CPUS).contains(&cpus) { cpus as usize } else { 1 };
    Ok(NonZero::new(cpus).unwrap_or(NonZero::<usize>::MIN))
}

pub fn current_os_id() -> Option<u64> {
    let r: i64;
    // SAFETY: MGPD takes no arguments and returns the calling task id.
    unsafe {
        r = crate::sys::pal::trap::trap(N_MK_GETPID, 0, 0, 0, 0, 0, 0);
    }
    if r < 0 {
        None
    } else {
        Some(r as u64)
    }
}

pub fn yield_now() {
    raw_yield();
}

// The label of the calling thread (MkThreadName op 0), which a process list
// shows beside its pid; the kernel keeps its first 16 bytes, cut at a whole
// character. the set_name of std has no way to answer an error: a name the kernel
// refuses (not UTF-8, or holding a control character) leaves the thread with
// the label it had, as the refusal of pthread_setname_np does on Linux.
pub fn set_name(name: &CStr) {
    let name = name.to_bytes();
    // SAFETY: op 0 reads at most `name.len()` bytes from `name`, which is
    // the readable memory of this thread, and writes nothing of those of the caller.
    unsafe {
        let (ptr, len) = (name.as_ptr() as u64, name.len() as u64);
        crate::sys::pal::trap::trap(N_MK_THREAD_NAME, 0, 0, ptr, len, 0, 0);
    }
}

pub fn sleep(dur: Duration) {
    let ms = dur.as_millis().min(u64::MAX as u128) as u64;
    let start = now_ms();
    while now_ms().wrapping_sub(start) < ms {
        raw_yield();
    }
}
