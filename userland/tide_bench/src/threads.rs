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
//! The Pool of the engine on std threads: workers take chunks from a shared
//! counter, so a slow worker never holds up the rest.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use tide_engine::pool::Pool;

pub struct Threads {
    pub n: usize,
}

impl Pool for Threads {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        let chunks: Vec<Mutex<&mut [f32]>> = data.chunks_mut(chunk_len).map(Mutex::new).collect();
        let next = AtomicUsize::new(0);
        let work = || loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(chunk) = chunks.get(i) else { break };
            // Each chunk is taken once, so its lock is never contended; a poisoned
            // one means `f` panicked on another worker, which the scope re-raises.
            f(i, &mut chunk.lock().unwrap_or_else(|p| p.into_inner()));
        };
        if self.n <= 1 || chunks.len() <= 1 {
            return work();
        }
        std::thread::scope(|s| {
            for _ in 1..self.n.min(chunks.len()) {
                s.spawn(work);
            }
            work();
        });
    }
}
