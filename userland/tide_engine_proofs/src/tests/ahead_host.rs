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
//! The host side the reads-ahead proofs run on: a `Park` that sleeps on a
//! condition variable, and parts in memory whose reads take a set time and
//! note when they began.

use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use tide_engine::pool::Park;
use tide_engine::tide::{IoError, PartRead, Parts};

#[derive(Default)]
pub struct Sleep(Mutex<()>, Condvar);

impl Park for Sleep {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        let mut held = self.0.lock().unwrap();
        while word.load(std::sync::atomic::Ordering::Acquire) == expected {
            held = self.1.wait(held).unwrap();
        }
    }
    fn wake_all(&self, _: &AtomicU32) {
        let _held = self.0.lock().unwrap();
        self.1.notify_all();
    }
}

/// Parts in memory, each read sleeping `delay` and noting when it began.
pub struct Files(Vec<Vec<u8>>, Duration, Arc<Mutex<Vec<Instant>>>);

impl PartRead for Files {
    fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, IoError> {
        self.2.lock().unwrap().push(Instant::now());
        std::thread::sleep(self.1);
        let f = self.0.get(part).ok_or(IoError::Device)?;
        let from = (offset as usize).min(f.len());
        let n = out.len().min(f.len() - from);
        out[..n].copy_from_slice(&f[from..from + n]);
        Ok(n)
    }
}

pub fn opened(p: Vec<Vec<u8>>, delay: Duration) -> (Parts<Files>, Arc<Mutex<Vec<Instant>>>) {
    let lens: Vec<u64> = p.iter().map(|b| b.len() as u64).collect();
    let began = Arc::new(Mutex::new(Vec::new()));
    (Parts::new(Files(p, delay, Arc::clone(&began)), &lens), began)
}
