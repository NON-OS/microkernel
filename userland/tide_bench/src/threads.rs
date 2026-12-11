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
//! The Pool of the engine on a fixed set of rayon workers, started once.

use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};
use tide_engine::pool::Pool;

pub struct Threads {
    pool: ThreadPool,
}

impl Threads {
    pub fn new(n: usize) -> Result<Threads, String> {
        let pool =
            ThreadPoolBuilder::new().num_threads(n.max(1)).build().map_err(|e| e.to_string())?;
        Ok(Threads { pool })
    }
}

impl Pool for Threads {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        self.pool.install(|| data.par_chunks_mut(chunk_len).enumerate().for_each(|(i, c)| f(i, c)));
    }
}
