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
//! The night of the drafter (`Service::night`): run when engine.tide has had no
//! request and no work for IDLE_MS, so it learns while no one is waiting on
//! it. Each run is a line on the kernel log: the lessons, the examples, the
//! held-out acceptance before and after, whether the drafter keeps the new
//! adapter (and its digest), and the milliseconds it took.

use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::string::String;
use tide_engine::adapt::Night;
use tide_engine::service::{Host, Service};

/// How long the service is idle before a night runs.
pub const IDLE_MS: u64 = 60_000;
/// The seed the first adapter of a drafter starts from.
const SEED: u64 = 1;

/// Runs a night on every model with a draft; the handle of each run, what came
/// of it and the milliseconds it took.
pub fn tonight(host: &mut TideHost, s: &mut Service) -> alloc::vec::Vec<(u32, Night, u64)> {
    let begun = host.now_ms();
    let runs = s.night(host, SEED);
    let ms = host.now_ms().saturating_sub(begun);
    runs.into_iter()
        .map(|(model, n)| {
            note(line(model, &n, ms).as_bytes());
            (model, n, ms)
        })
        .collect()
}

/// What the drafter drafts with after `n`: the new adapter, by the first
/// bytes of its digest, or what it had.
pub fn kept(n: &Night) -> String {
    match &n.kept {
        Some(h) => {
            let d = h.digest();
            format!("kept adapter {:02x}{:02x}{:02x}{:02x}", d[0], d[1], d[2], d[3])
        }
        None => String::from("kept what it had"),
    }
}

/// The line of the kernel log for a night on `model`.
pub fn line(model: u32, n: &Night, ms: u64) -> String {
    format!(
        "[TIDE] night model {model}: {} lessons, {} examples learned, held-out {} -> {} of {}, {}, {ms} ms\n",
        n.lessons,
        n.learned,
        n.before,
        n.after,
        n.held,
        kept(n)
    )
}
