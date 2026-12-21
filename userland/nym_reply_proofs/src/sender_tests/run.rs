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

//! The scripted run of the sender and what it is read back as: departures
//! and the count each second.

use super::*;

/// Run the sender for `horizon` with jobs arriving at `arrivals` (time,
/// frames), the cover builder failing when `no_cover`.
pub(super) fn run(
    profile: Profile,
    horizon: u64,
    arrivals: &[(u64, usize)],
    seed: u64,
    fail_at: Option<usize>,
    no_cover: bool,
) -> Run {
    let mut rng = SplitMix(seed);
    let mut clocks = Clocks::start(0, profile, rng.next(), rng.next());
    let mut queue: Queue<u32> = Queue::new();
    let mut out = Run {
        gateway: Gateway { left: Vec::new(), fail_at },
        done: Vec::new(),
        arrived: Vec::new(),
        failed: None,
        empty_ticks: 0,
    };
    let mut next_job = 0usize;
    loop {
        let now = clocks.next_ns();
        if now >= horizon {
            return out;
        }
        while next_job < arrivals.len() && arrivals[next_job].0 <= now {
            let (at, frames) = arrivals[next_job];
            if queue.push(job(next_job as u32, frames)).is_ok() {
                out.arrived.push(at);
            } else {
                out.arrived.push(u64::MAX);
            }
            next_job += 1;
        }
        let cover =
            |tick: Tick| (!no_cover).then(|| vec![if tick == Tick::Loop { b'L' } else { b'D' }]);
        let gateway = &mut out.gateway;
        match step(now, profile, &mut clocks, &mut queue, rng.next(), cover, |f| {
            gateway.write(now, f)
        }) {
            Step::Idle => panic!("a tick was due at {now}"),
            Step::Real { done } => {
                if let Some((_, id)) = done {
                    out.done.push((id, now));
                }
            }
            Step::Cover(_) => {}
            Step::NoCover(_) => out.empty_ticks += 1,
            Step::Failed { dropped, owner, .. } => {
                out.failed = Some((dropped.into_iter().map(|j| j.done).collect(), owner));
                return out;
            }
        }
    }
}

pub(super) fn poisson(
    rng: &mut SplitMix,
    mean: u64,
    horizon: u64,
    frames: usize,
) -> Vec<(u64, usize)> {
    let mut at = 0u64;
    let mut out = Vec::new();
    loop {
        at += crate::exp_delay::exp_delay_ns(rng.next(), mean).max(1);
        if at >= horizon {
            return out;
        }
        out.push((at, frames));
    }
}

pub(super) fn departures(r: &Run) -> Vec<(u64, Kind)> {
    r.gateway
        .left
        .iter()
        .map(|&(t, l)| (t, if matches!(l, Left::Real(_)) { Kind::Real } else { Kind::Drop }))
        .collect()
}

pub(super) fn per_second(r: &Run, horizon: u64) -> Vec<u64> {
    let mut counts = vec![0u64; (horizon / SECOND) as usize];
    for &(t, _) in &r.gateway.left {
        counts[(t / SECOND) as usize] += 1;
    }
    counts
}
