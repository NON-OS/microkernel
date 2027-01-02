// NONOS Operating System (AGPL-3.0-or-later)
//! What the driver did that no register keeps: its lines in the log, the
//! interrupts it wired, and what the unit could see at each step. Each
//! thread has its own.

use std::cell::{Cell, RefCell};
use std::sync::Mutex;
use std::thread::{current, ThreadId};

/// The first two words of an entry at each barrier.
type Entries = Vec<(u64, u64)>;
type Handler = fn(u32);

thread_local! {
    pub static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// A register the unit never answers in, by its offset.
    pub static STUCK: Cell<Option<u64>> = const { Cell::new(None) };
    /// The opcodes the unit took, in order.
    pub static COMMANDS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    /// CR0 each time the unit caught up with it.
    pub static CR0_SEEN: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    /// A stream, and what its entry was.
    pub static STE_SEEN: RefCell<Option<(u32, Entries)>> = const { RefCell::new(None) };
    /// A line the interrupt controller does not take.
    pub static REFUSED: Cell<u32> = const { Cell::new(0) };
    /// The lines made edge triggered, and those let through with a handler.
    pub static EDGES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    pub static WIRED: RefCell<Vec<(u32, Handler)>> = const { RefCell::new(Vec::new()) };
    pub static ENABLED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

pub fn configure_spi(intid: u32, edge: bool) -> Result<(), ()> {
    if edge {
        EDGES.with_borrow_mut(|all| all.push(intid));
    }
    Ok(())
}

pub fn register_irq_handler(intid: u32, handler: fn(u32)) -> Result<(), ()> {
    if REFUSED.get() == intid {
        return Err(());
    }
    WIRED.with_borrow_mut(|all| all.push((intid, handler)));
    Ok(())
}

pub fn enable_irq(intid: u32) {
    ENABLED.with_borrow_mut(|all| all.push(intid));
}

pub fn println(line: &[u8]) {
    Line::new().str(line).end();
}

/// A line of the log.
pub struct Line(String);

impl Line {
    pub fn new() -> Self {
        Line(String::new())
    }
    pub fn str(&mut self, text: &[u8]) -> &mut Self {
        self.0 += std::str::from_utf8(text).unwrap();
        self
    }
    pub fn dec(&mut self, value: u64) -> &mut Self {
        self.0 += &value.to_string();
        self
    }
    pub fn hex(&mut self, value: u64) -> &mut Self {
        self.0 += &format!("{value:#x}");
        self
    }
    pub fn end(&mut self) {
        LOG.with_borrow_mut(|log| log.push(std::mem::take(&mut self.0)));
    }
}

/// What the boot says once: once for each thread, as each has a unit.
pub struct BootOnce<T: 'static>(Mutex<Vec<(ThreadId, &'static T)>>);

impl<T> BootOnce<T> {
    pub const fn new() -> Self {
        BootOnce(Mutex::new(Vec::new()))
    }
    pub fn call_once(&self, make: impl FnOnce() -> T) {
        if self.get().is_none() {
            self.0.lock().unwrap().push((current().id(), Box::leak(Box::new(make()))));
        }
    }
    pub fn get(&self) -> Option<&'static T> {
        let all = self.0.lock().unwrap();
        all.iter().find(|(id, _)| *id == current().id()).map(|(_, said)| *said)
    }
}
