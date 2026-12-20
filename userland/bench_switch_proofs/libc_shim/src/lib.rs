// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! nonos_libc as the switch probe calls it, on the host: each notification
//! a word of pending bits and a condition variable in a slot table, taken
//! and cleared by a wait as the kernel does; the worker seat a host thread.
//! `model` lets a test make the next object fail, or drop every signal so
//! the partner never hears one.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub const KIND_NOTIFICATION: u8 = 4;
const EEXIST: i64 = -17;
const EBADF: i64 = -9;
const ETIMEDOUT: i64 = -110;

type Ntf = Arc<(Mutex<u64>, Condvar)>;
pub(crate) static SLOTS: Mutex<Option<HashMap<u32, Ntf>>> = Mutex::new(None);
pub(crate) static FAIL_NEW: AtomicBool = AtomicBool::new(false);
pub(crate) static DROP_SIGNALS: AtomicBool = AtomicBool::new(false);

fn slot(n: u32) -> Option<Ntf> {
    SLOTS.lock().unwrap().as_ref().and_then(|t| t.get(&n).cloned())
}

pub fn object_new(kind: u8, dst: u32) -> i64 {
    let mut t = SLOTS.lock().unwrap();
    let t = t.get_or_insert_with(HashMap::new);
    if kind != KIND_NOTIFICATION || FAIL_NEW.load(Ordering::Acquire) || t.contains_key(&dst) {
        return EEXIST;
    }
    t.insert(dst, Arc::new((Mutex::new(0), Condvar::new())));
    0
}

pub fn cap_delete(n: u32) -> i64 {
    let mut t = SLOTS.lock().unwrap();
    match t.get_or_insert_with(HashMap::new).remove(&n) {
        Some(_) => 0,
        None => EBADF,
    }
}

pub fn ntf_signal(n: u32, bits: u64) -> i64 {
    let Some(ntf) = slot(n) else { return EBADF };
    if !DROP_SIGNALS.load(Ordering::Acquire) {
        *ntf.0.lock().unwrap() |= bits;
        ntf.1.notify_all();
    }
    0
}

pub fn ntf_wait(n: u32, timeout_ns: u64) -> Result<u64, i64> {
    let Some(ntf) = slot(n) else { return Err(EBADF) };
    let (word, woken) = (&ntf.0, &ntf.1);
    let guard = word.lock().unwrap();
    let wait = Duration::from_nanos(timeout_ns);
    let (mut guard, _) = woken.wait_timeout_while(guard, wait, |bits| *bits == 0).unwrap();
    match core::mem::take(&mut *guard) {
        0 => Err(ETIMEDOUT),
        bits => Ok(bits),
    }
}

pub fn mk_yield() {
    std::thread::yield_now();
}

pub struct WorkerSeat {
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Default for WorkerSeat {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkerSeat {
    pub const fn new() -> Self {
        Self { thread: Mutex::new(None) }
    }

    pub fn busy(&self) -> bool {
        self.thread.lock().unwrap().as_ref().is_some_and(|h| !h.is_finished())
    }

    pub fn spawn(&self, job: fn(usize), arg: usize) -> Result<u32, i64> {
        let mut t = self.thread.lock().unwrap();
        if t.as_ref().is_some_and(|h| !h.is_finished()) {
            return Err(-16);
        }
        *t = Some(std::thread::spawn(move || job(arg)));
        Ok(1)
    }
}

pub mod model;
