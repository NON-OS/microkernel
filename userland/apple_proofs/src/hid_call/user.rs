// NONOS Operating System (AGPL-3.0-or-later)
//! The process making the call: the endpoint it serves, and the memory it
//! may write. Both user copies refuse to run while the relay is held.

use std::cell::{Cell, RefCell};

use super::lock::RELAY;

/// Why a copy failed, as far as the handler reads it.
#[derive(Debug)]
pub struct Fault;

#[derive(Default)]
struct User {
    serves: String,
    pid: u32,
    mapped: (u64, usize),
    memory: Vec<u8>,
    lost_before_copy: bool,
}

thread_local! {
    static USER: RefCell<User> = RefCell::default();
}

thread_local! {
    static PID: Cell<u32> = const { Cell::new(40) };
}

/// The process making the calls ended, and another was started in its place.
pub fn start_again() {
    PID.set(PID.get() + 1);
}

/// The caller serves `name` and may write `len` bytes from `at` on.
pub fn caller(name: &str, at: u64, len: usize) {
    USER.with(|u| {
        *u.borrow_mut() = User {
            serves: name.into(),
            pid: PID.get(),
            mapped: (at, len),
            memory: vec![0; len],
            lost_before_copy: false,
        }
    });
}

/// The buffer passes its check and is unmapped before the copy.
pub fn unmap_before_copy() {
    USER.with(|u| u.borrow_mut().lost_before_copy = true);
}

pub fn memory() -> Vec<u8> {
    USER.with(|u| u.borrow().memory.clone())
}

pub fn caller_owns(name: &str) -> bool {
    USER.with(|u| u.borrow().serves == name)
}

/// As much of an endpoint as the handler reads.
pub struct Endpoint {
    pub pid: u32,
}

pub fn lookup_service(name: &str) -> Option<Endpoint> {
    USER.with(|u| (u.borrow().serves == name).then(|| Endpoint { pid: u.borrow().pid }))
}

pub fn validate_user_write(at: u64, len: usize) -> Result<(), Fault> {
    assert!(!RELAY.is_held(), "user memory looked at with the relay held");
    USER.with(|u| {
        let (base, room) = u.borrow().mapped;
        let end = at.checked_add(len as u64).ok_or(Fault)?;
        (at != 0 && at >= base && end <= base + room as u64).then_some(()).ok_or(Fault)
    })
}

pub fn write_user_bytes(at: u64, bytes: &[u8]) -> Result<(), Fault> {
    validate_user_write(at, bytes.len())?;
    USER.with(|u| {
        let mut u = u.borrow_mut();
        if u.lost_before_copy {
            return Err(Fault);
        }
        let from = (at - u.mapped.0) as usize;
        u.memory[from..from + bytes.len()].copy_from_slice(bytes);
        Ok(())
    })
}
