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

//! The text of the trace: one header and one CSV row a frame, the same from the
//! capsule and the host harness.

use alloc::format;
use alloc::string::String;

use super::record::Stages;

pub const TAG: &str = "[FTRACE]";
pub const COLUMNS: &str =
    "frame,ready_ns,wake_ns,damage_ns,composite_ns,flip_ns,total_ns,rects,pixels";

pub fn header(clock: &str, per_ms: u64) -> String {
    format!("{TAG} # clock={clock} ticks_per_ms={per_ms}\n{TAG} {COLUMNS}\n")
}

pub fn ns(ticks: u64, per_ms: u64) -> u64 {
    if per_ms == 0 {
        return 0;
    }
    let n = ticks as u128 * 1_000_000 / per_ms as u128;
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// One frame. An empty field is a stage the frame did not have.
pub fn row(frame: u32, s: &Stages, rects: u32, pixels: u64, per_ms: u64) -> String {
    let opt = |t: Option<u64>| t.map(|t| format!("{}", ns(t, per_ms))).unwrap_or_default();
    format!(
        "{TAG} {frame},{},{},{},{},{},{},{rects},{pixels}\n",
        opt(s.ready),
        opt(s.wake),
        ns(s.damage, per_ms),
        ns(s.composite, per_ms),
        ns(s.flip, per_ms),
        ns(s.total, per_ms),
    )
}

/// Under the row of a frame: the frame shows input posted `ms` milliseconds
/// before it ended, on the uptime clock of the kernel: the software share of
/// input to photon, from the arrival of the event to the frame handed out.
/// With the counter stamp of the router, router to flip in nanoseconds beside it:
/// from the receipt of the router, not the post of the kernel, so never end to end.
pub fn input(frame: u32, ms: u32, ns: Option<u64>) -> String {
    input_ns(frame, ms, ns, (None, None))
}

/// `input`, with the post of the kernel to the flip and the wait of the router from
/// the post to its taking the input, both in nanoseconds on the uptime
/// clock, after the field of the router: posted to photon end to end, and
/// what of it the wake of the router took.
pub fn input_ns(
    frame: u32,
    ms: u32,
    ns: Option<u64>,
    (kernel, wait): (Option<u64>, Option<u64>),
) -> String {
    let mut out = format!("{TAG} # input frame={frame} posted_to_flip_ms={ms}");
    for (name, v) in
        [("router_to_flip_ns", ns), ("kernel_to_flip_ns", kernel), ("router_wait_ns", wait)]
    {
        if let Some(v) = v {
            out += &format!(" {name}={v}");
        }
    }
    out + "\n"
}

/// Under the row of a frame: the plane scanned a client buffer out, and the
/// frame composed nothing but the band (its `pixels`).
pub fn direct(frame: u32, handle: u64) -> String {
    format!("{TAG} # direct frame={frame} handle={handle:#x}\n")
}
