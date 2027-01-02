// NONOS Operating System (AGPL-3.0-or-later)
//! A TLB that writes down each request, with the entry of the page as it
//! was then.

use std::cell::{Cell, RefCell};
use std::sync::atomic::Ordering;

use super::manager::mapping::tables::entry;
use super::manager::shootdown::request::REQ_PENDING_ACKS;
use crate::memory::addr::VirtAddr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Did {
    /// `invalidate_page`, while the entry of the page read as this.
    Page(u64, u64),
    /// `invalidate_page_here`, the same.
    Here(u64, u64),
    All,
    /// `synchronize_fetches`, with this many acknowledgements still owed.
    Synced(u32),
    /// A round was asked for: address, pages, address space.
    Round(u64, u32, u32),
}

thread_local! {
    pub static EVERY_CPU: Cell<bool> = const { Cell::new(true) };
    pub static LOG: RefCell<Vec<Did>> = const { RefCell::new(Vec::new()) };
}

pub fn did(what: Did) {
    LOG.with_borrow_mut(|log| log.push(what));
}

pub fn reaches_every_cpu() -> bool {
    EVERY_CPU.get()
}

pub fn invalidate_page(va: VirtAddr) {
    did(Did::Page(va.as_u64(), entry(va)));
}

pub fn invalidate_page_here(va: VirtAddr) {
    did(Did::Here(va.as_u64(), entry(va)));
}

pub fn invalidate_all() {
    did(Did::All);
}

pub fn synchronize_fetches() {
    did(Did::Synced(REQ_PENDING_ACKS.load(Ordering::Acquire)));
}
