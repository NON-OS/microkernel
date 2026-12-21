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

//! net.nym's sender, run against a scripted gateway: the real clocks, queue
//! and step, simulated time. What leaves, and when, is all a link observer
//! sees; these hold it to the Loopix model and to the client's contract.

use std::collections::VecDeque;

use crate::cover_model::{gaps, ks_two_sample, loopix, Kind, Rates};
use crate::mixnet::cover_clock::{Clocks, Profile, Tick, LOW_RATE, NYM_RATE, RESYNC_NS};
use crate::outbound::queue::{Frame, Job, Queue, QUEUE_MAX_FRAMES};
use crate::outbound::step::{step, Step};

const SECOND: u64 = 1_000_000_000;
const HOUR: u64 = 3600 * SECOND;
struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Left {
    Real(u32),
    Loop,
    Drop,
}

/// The gateway double: it records every frame with the time it arrived, and
/// refuses the write numbered `fail_at`.
struct Gateway {
    left: Vec<(u64, Left)>,
    fail_at: Option<usize>,
}

impl Gateway {
    fn write(&mut self, now: u64, frame: &Frame) -> Result<(), u16> {
        if Some(self.left.len()) == self.fail_at {
            return Err(5);
        }
        let bytes = match frame {
            Frame::Sphinx(b) | Frame::Raw(b) => b,
        };
        let left = match bytes[0] {
            b'L' => Left::Loop,
            b'D' => Left::Drop,
            _ => Left::Real(u32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]])),
        };
        self.left.push((now, left));
        Ok(())
    }
}

fn job(id: u32, frames: usize) -> Job<u32> {
    let frames: VecDeque<Frame> = (0..frames)
        .map(|_| {
            let mut f = vec![b'R'];
            f.extend_from_slice(&id.to_le_bytes());
            Frame::Sphinx(f)
        })
        .collect();
    Job { owner: Some((7, id)), frames, done: id }
}

type Failed = (Vec<u32>, Option<(u32, u32)>);
struct Run {
    gateway: Gateway,
    /// Each job's completion: (job id, time).
    done: Vec<(u32, u64)>,
    /// Arrival time of each job.
    arrived: Vec<u64>,
    failed: Option<Failed>,
    empty_ticks: usize,
}

mod model_tests;
mod queue_tests;
mod run;
