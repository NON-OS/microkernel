// NONOS mio selector. NONOS has no epoll; readiness is pushed by the
// net.sockets service (ready.rs has the wire). Each registration is WATCHed
// for the thread that selects, under a token naming its slot and the
// generation it was registered in, and `select` waits in that thread's own
// inbox for a doorbell, which carries every registration that rose.
//
// One ARM per select. It acknowledges the doorbell the last select read,
// letting the next one go, and its reply hands over anything not yet told:
// including what a doorbell carried if it was lost, which happens when it
// lands while this thread waits on a call's reply (the kernel drops every
// message there that is not that reply). So nothing is ever missed, and a
// select that finds the ARM reply non-empty returns without waiting.
//
// A registration net.sockets will not watch (an older service, or a socket
// kind it does not watch) is polled as before, in slices, alongside the
// wait. A waker in another thread rings the selecting thread's inbox.

use std::io;
use std::os::fd::RawFd;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::net::{poll_handle, sk, BODY, POLL_READABLE, POLL_WRITABLE};
use super::ready::{
    self, parse, shorter, slot_of, token_of, told, wait_for, watch_body, Bell, Wait, DOORBELL_MAX,
};
use super::syscall::{sys6, tag4};
use crate::{Interest, Token};

const MAX_REGS: usize = 1024;
/// How often a registration that is polled, not watched, is looked at.
const POLL_SLICE: Wait = Wait::Ms(10);

/// Who rings a registration: nobody yet, a thread net.sockets rings, or
/// nobody ever (net.sockets would not watch it, so it is polled).
#[derive(Clone, Copy, PartialEq, Eq)]
enum By {
    None,
    Thread(u32),
    Polled,
}

#[derive(Clone, Copy)]
struct Reg {
    fd: RawFd,
    token: Token,
    interest: u8,
    active: bool,
    gen: u32,
    by: By,
}

struct Inner {
    regs: Vec<Reg>,
    /// The seq of the doorbell the last select read, to ARM.
    last_seq: u64,
    /// Readiness learned outside a select (a WATCH's answer).
    ready: Vec<Event>,
}

pub struct Selector {
    #[cfg(debug_assertions)]
    id: usize,
    // Shared across clones: tokio registers I/O sources through a `Registry`
    // (a clone of this selector) while the runtime parks by selecting on the
    // original, so both must see one registration table.
    inner: Arc<Mutex<Inner>>,
}

#[cfg(debug_assertions)]
static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

static WOKEN: AtomicBool = AtomicBool::new(false);
static WAKER_TOKEN: AtomicUsize = AtomicUsize::new(usize::MAX);
/// The thread selecting now (or last), which a waker rings.
static SELECTING: AtomicU32 = AtomicU32::new(0);

pub(crate) fn signal_wake() {
    WOKEN.store(true, Ordering::Release);
    ring_selecting();
}

/// Ring the thread blocked in select, if it is another: something it must
/// see is waiting outside its inbox. Should the send fail, what is waiting
/// is still seen at the next select's start.
fn ring_selecting() {
    let tid = SELECTING.load(Ordering::Acquire);
    if tid != 0 && tid != current_tid() {
        // SAFETY: MISP reads the four bytes of BREAK, valid for the call.
        unsafe {
            sys6(tag4(b"MISP"), u64::from(tid), ready::BREAK.as_ptr() as u64, 4, 0, 0, 0);
        }
    }
}

pub(crate) fn set_waker_token(token: Token) {
    WAKER_TOKEN.store(token.0, Ordering::Release);
}

fn current_tid() -> u32 {
    // SAFETY: MGPD takes no arguments and returns the calling thread's pid.
    let pid = unsafe { sys6(tag4(b"MGPD"), 0, 0, 0, 0, 0, 0) };
    u32::try_from(pid).unwrap_or(0)
}

/// WATCH `r` (in `slot`) for `tid`: who rings it now, and the level it
/// answered when net.sockets watches it.
fn watch(r: &Reg, slot: usize, tid: u32) -> (By, u8) {
    let Some(handle) = std::os::fd::nonos_socket_handle(r.fd) else { return (By::Polled, 0) };
    let body = watch_body(handle, r.interest, token_of(slot, r.gen), tid);
    match sk(ready::OP_WATCH, &body, 1) {
        Some(rx) => (By::Thread(tid), rx.get(BODY).copied().unwrap_or(0)),
        None => (By::Polled, 0),
    }
}

fn unwatch(r: &Reg) {
    if let (By::Thread(_), Some(handle)) = (r.by, std::os::fd::nonos_socket_handle(r.fd)) {
        let _ = sk(ready::OP_UNWATCH, &handle.to_le_bytes(), 0);
    }
}

/// ARM `seq` (0 for none) from this thread: what its reply hands over.
fn arm(seq: u64) -> Option<Bell> {
    let rx = sk(ready::OP_ARM, &seq.to_le_bytes(), DOORBELL_MAX)?;
    parse(rx.get(BODY..)?)
}

/// What came to this thread's inbox within `wait`.
enum Came {
    Bell(Bell),
    Break,
    Nothing,
}

fn receive(wait: Wait) -> Came {
    let ms = match wait {
        Wait::Look => return Came::Nothing,
        Wait::Forever => 0,
        Wait::Ms(ms) => ms,
    };
    let mut buf = vec![0u8; DOORBELL_MAX];
    // SAFETY: MIRC writes at most buf.len() bytes into buf, which outlives
    // the call. Endpoint 0 is this thread's own inbox.
    let n = unsafe { sys6(tag4(b"MIRC"), 0, buf.as_mut_ptr() as u64, buf.len() as u64, ms, 0, 0) };
    let Ok(n) = usize::try_from(n) else { return Came::Nothing };
    let got = &buf[..n.min(buf.len())];
    if ready::is_break(got) {
        return Came::Break;
    }
    match parse(got) {
        Some(bell) => Came::Bell(bell),
        // Anything else here (a late reply to a call that gave up) is not
        // this selector's.
        None => Came::Nothing,
    }
}

fn to_event(r: &Reg, bits: u8) -> Option<Event> {
    let t = told(bits);
    let readable = t.readable && r.interest & POLL_READABLE != 0;
    let writable = t.writable && r.interest & POLL_WRITABLE != 0;
    (readable || writable || t.read_closed || t.error).then_some(Event {
        token: r.token,
        readable,
        writable,
        read_closed: t.read_closed,
        error: t.error,
    })
}

impl Selector {
    pub fn new() -> io::Result<Selector> {
        Ok(Selector {
            #[cfg(debug_assertions)]
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            inner: Arc::new(Mutex::new(Inner { regs: Vec::new(), last_seq: 0, ready: Vec::new() })),
        })
    }

    pub fn try_clone(&self) -> io::Result<Selector> {
        Ok(Selector {
            #[cfg(debug_assertions)]
            id: self.id,
            inner: Arc::clone(&self.inner),
        })
    }

    #[cfg(debug_assertions)]
    pub fn id(&self) -> usize {
        self.id
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        match self.inner.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        }
    }

    /// The thread to ring for a new registration: the one selecting, or
    /// this one until a select says otherwise.
    fn waiter() -> u32 {
        match SELECTING.load(Ordering::Acquire) {
            0 => current_tid(),
            tid => tid,
        }
    }

    fn watch_slot(inner: &mut Inner, slot: usize, tid: u32) {
        let r = inner.regs[slot];
        let (by, level) = watch(&r, slot, tid);
        inner.regs[slot].by = by;
        if let Some(e) = to_event(&inner.regs[slot], level) {
            inner.ready.push(e);
            ring_selecting();
        }
    }

    pub fn register(&self, fd: RawFd, token: Token, interests: Interest) -> io::Result<()> {
        let mut inner = self.lock();
        let slot = match inner.regs.iter().position(|r| !r.active) {
            Some(i) => i,
            None if inner.regs.len() < MAX_REGS => {
                inner.regs.push(Reg {
                    fd: -1,
                    token,
                    interest: 0,
                    active: false,
                    gen: 0,
                    by: By::None,
                });
                inner.regs.len() - 1
            }
            None => {
                return Err(io::Error::new(
                    io::ErrorKind::Other,
                    "mio selector registration table full",
                ))
            }
        };
        let gen = inner.regs[slot].gen.wrapping_add(1);
        inner.regs[slot] =
            Reg { fd, token, interest: to_bits(interests), active: true, gen, by: By::None };
        Self::watch_slot(&mut inner, slot, Self::waiter());
        Ok(())
    }

    pub fn reregister(&self, fd: RawFd, token: Token, interests: Interest) -> io::Result<()> {
        let mut inner = self.lock();
        let Some(slot) = inner.regs.iter().position(|r| r.active && r.fd == fd) else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "reregister of an unregistered fd",
            ));
        };
        let r = &mut inner.regs[slot];
        r.token = token;
        r.interest = to_bits(interests);
        r.gen = r.gen.wrapping_add(1);
        Self::watch_slot(&mut inner, slot, Self::waiter());
        Ok(())
    }

    pub fn deregister(&self, fd: RawFd) -> io::Result<()> {
        let mut inner = self.lock();
        let Some(slot) = inner.regs.iter().position(|r| r.active && r.fd == fd) else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "deregister of an unregistered fd",
            ));
        };
        unwatch(&inner.regs[slot]);
        let r = &mut inner.regs[slot];
        r.active = false;
        r.by = By::None;
        Ok(())
    }

    pub fn select(&self, events: &mut Events, timeout: Option<Duration>) -> io::Result<()> {
        events.clear();
        let me = current_tid();
        SELECTING.store(me, Ordering::Release);
        let deadline = timeout.map(|t| Instant::now() + t);
        let mut inner = self.lock();

        // A thread selecting for the first time takes every watch over.
        for slot in 0..inner.regs.len() {
            let r = inner.regs[slot];
            if r.active && r.by != By::Thread(me) && r.by != By::Polled {
                Self::watch_slot(&mut inner, slot, me);
            }
        }
        events.append(&mut inner.ready);
        self.woken(events);

        // The one ARM: the last doorbell read, or 0 when none or lost. A
        // thread net.sockets rings nothing for has nothing to ARM.
        let seq = core::mem::take(&mut inner.last_seq);
        let rung = inner.regs.iter().any(|r| r.active && r.by == By::Thread(me));
        if seq != 0 || rung {
            if let Some(bell) = arm(seq) {
                Self::tell(&inner, &bell, events);
            }
        }
        loop {
            // A wake from another task takes priority: `ring_selecting`
            // breaks the wait below, and the loop comes back here before
            // anything else, so a waker fired during the wait is never
            // missed.
            self.woken(events);
            Self::sweep_polled(&inner, events);
            if !events.is_empty() {
                return Ok(());
            }
            let left = match deadline {
                None => Wait::Forever,
                Some(d) => wait_for(Some(d.saturating_duration_since(Instant::now()))),
            };
            let polled = inner.regs.iter().any(|r| r.active && r.by == By::Polled);
            let wait = if polled { shorter(left, POLL_SLICE) } else { left };
            if wait == Wait::Look {
                return Ok(());
            }
            // The waker may hold the table's lock to register; never wait
            // with it held.
            drop(inner);
            let came = receive(wait);
            inner = self.lock();
            match came {
                Came::Bell(bell) => {
                    inner.last_seq = bell.seq;
                    Self::tell(&inner, &bell, events);
                }
                Came::Break => {}
                Came::Nothing => {}
            }
            events.append(&mut inner.ready);
            self.woken(events);
            if !events.is_empty() {
                return Ok(());
            }
            if let Some(d) = deadline {
                if Instant::now() >= d {
                    return Ok(());
                }
            }
        }
    }

    fn woken(&self, events: &mut Events) {
        if WOKEN.swap(false, Ordering::AcqRel) {
            let tok = WAKER_TOKEN.load(Ordering::Acquire);
            if tok != usize::MAX {
                events.push(Event {
                    token: Token(tok),
                    readable: true,
                    writable: false,
                    read_closed: false,
                    error: false,
                });
            }
        }
    }

    /// The registrations a doorbell names, as mio events. A token for a
    /// slot since deregistered or registered again is stale, and dropped.
    fn tell(inner: &Inner, bell: &Bell, events: &mut Events) {
        for &(token, bits) in &bell.entries {
            let (slot, gen) = slot_of(token);
            let Some(r) = inner.regs.get(slot).filter(|r| r.active && r.gen == gen) else {
                continue;
            };
            if let Some(e) = to_event(r, bits) {
                events.push(e);
            }
        }
    }

    /// One look at every registration net.sockets would not watch. The
    /// reply's bits share OP_POLL's layout with a doorbell's (readable,
    /// writable, finished, error), so the full byte goes to `to_event`
    /// unmasked, same as a pushed doorbell: a finished peer or a failed
    /// connect must still be told even on a socket net.sockets never watches.
    fn sweep_polled(inner: &Inner, events: &mut Events) {
        for r in inner.regs.iter().filter(|r| r.active && r.by == By::Polled) {
            let bits = match std::os::fd::nonos_socket_handle(r.fd) {
                Some(handle) => poll_handle(handle),
                None => 0,
            };
            if let Some(e) = to_event(r, bits) {
                events.push(e);
            }
        }
    }
}

fn to_bits(interests: Interest) -> u8 {
    let mut bits = 0;
    if interests.is_readable() {
        bits |= POLL_READABLE;
    }
    if interests.is_writable() {
        bits |= POLL_WRITABLE;
    }
    bits
}

// mio's per-event view. Unlike the epoll backend's raw `epoll_event`, NONOS has
// no C event struct, so this is a plain record the `event` accessors read.
#[derive(Debug, Clone, Copy)]
pub struct Event {
    token: Token,
    readable: bool,
    writable: bool,
    read_closed: bool,
    error: bool,
}

pub type Events = Vec<Event>;

pub mod event {
    use super::Event;
    use crate::Token;
    use std::fmt;

    pub fn token(event: &Event) -> Token {
        event.token
    }

    pub fn is_readable(event: &Event) -> bool {
        event.readable
    }

    pub fn is_writable(event: &Event) -> bool {
        event.writable
    }

    pub fn is_error(event: &Event) -> bool {
        event.error
    }

    pub fn is_read_closed(event: &Event) -> bool {
        event.read_closed
    }

    pub fn is_write_closed(_event: &Event) -> bool {
        false
    }

    pub fn is_priority(_event: &Event) -> bool {
        false
    }

    pub fn is_aio(_event: &Event) -> bool {
        false
    }

    pub fn is_lio(_event: &Event) -> bool {
        false
    }

    pub fn debug_details(f: &mut fmt::Formatter<'_>, event: &Event) -> fmt::Result {
        write!(
            f,
            "token: {:?}, readable: {}, writable: {}",
            event.token, event.readable, event.writable
        )
    }
}
