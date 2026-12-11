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
//! The frame time of the City, for its release gate. It compiles to nothing
//! without `city-frametime`. With it, the capsule opens a recorded log of 16
//! agents built into it as a recording, held at its end, and every 60 frames
//! says on the serial line how long its paints took, as a sum ([CITY-FT]) and
//! as the spread of the 60 (frame_spread.rs, [CITY-FRAMES]). The log is the 16-agent
//! load fixture userland/city_proofs/vectors/terminal16.nevl: capsule_terminal
//! own files dealt to 16 builders by city_feed, not a record of who wrote them.
//!
//! Timing comes from the monotonic uptime clock, never the wall clock.

#[cfg(feature = "city-frametime")]
mod on {
    use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

    use nonos_city::recorder::Playhead;
    use nonos_libc::slice::bytes::debug_line;
    use nonos_libc::time::mk_uptime_ms;

    use crate::city::recordings::{from_logs, Replay};
    use crate::city::timeline::Timeline;

    const RECORDED: &[u8] = include_bytes!("../../../city_proofs/vectors/terminal16.nevl");
    const WINDOW: u64 = 60;
    static FRAMES: AtomicU64 = AtomicU64::new(0);
    static TOTAL_MS: AtomicU64 = AtomicU64::new(0);
    /// The paint times of the window, one per frame, in the order painted.
    static TIMES: [AtomicU32; WINDOW as usize] = [const { AtomicU32::new(0) }; WINDOW as usize];

    /// The recorded log as a recording, held at its last record.
    pub fn recorded() -> Option<Result<(Replay, Timeline), &'static str>> {
        Some(from_logs(alloc::vec![RECORDED.to_vec()], "terminal16.nevl").map(|replay| {
            let mut timeline = Timeline::new();
            timeline.playhead = Playhead::Held { at: replay.tape.span().1 };
            (replay, timeline)
        }))
    }

    pub fn begin() -> u64 {
        mk_uptime_ms() as u64
    }

    /// One paint of `w` by `h` ended; every 60th says the sum of the window.
    pub fn end(start: u64, (w, h): (u32, u32)) {
        let end = mk_uptime_ms() as u64;
        crate::city::frame_slow::frame(start, end);
        let took = end.saturating_sub(start);
        let total = TOTAL_MS.fetch_add(took, Ordering::Relaxed) + took;
        let n = FRAMES.fetch_add(1, Ordering::Relaxed) + 1;
        TIMES[((n - 1) % WINDOW) as usize]
            .store(took.min(u32::MAX as u64) as u32, Ordering::Relaxed);
        if !n.is_multiple_of(WINDOW) {
            return;
        }
        // Paints all under the millisecond of the clock have no rate to say.
        let fps = match (n * 1000).checked_div(total) {
            Some(fps) => alloc::format!("{fps}"),
            None => alloc::string::String::from("not measured, every paint under 1 ms"),
        };
        // The heap high-water mark beside what it holds now and its size.
        let heap = nonos_libc::heap_stats();
        let (used, peak, size) = (heap.used >> 10, heap.peak >> 10, heap.size >> 10);
        let line = alloc::format!(
            "[CITY-FT] 16 agents, recorded log: frames={n} total_ms={total} paint_fps={fps} at {w}x{h} heap_used_kb={used} heap_peak_kb={peak} heap_kb={size}\n"
        );
        debug_line(line.as_ref());
        let mut times = TIMES.each_ref().map(|t| t.load(Ordering::Relaxed));
        if let Some((p50, p99, max)) = crate::city::frame_spread::spread(&mut times) {
            let line = alloc::format!(
                "[CITY-FRAMES] last {WINDOW} paints: p50_ms={p50} p99_ms={p99} max_ms={max} at {w}x{h}\n"
            );
            debug_line(line.as_ref());
        }
        debug_line(crate::city::frame_slow::said((w, h)).as_ref());
    }
}

#[cfg(not(feature = "city-frametime"))]
mod on {
    use crate::city::recordings::Replay;
    use crate::city::timeline::Timeline;

    pub fn recorded() -> Option<Result<(Replay, Timeline), &'static str>> {
        None
    }

    pub fn begin() -> u64 {
        0
    }

    pub fn end(_start: u64, _size: (u32, u32)) {}
}

pub use on::{begin, end, recorded};
