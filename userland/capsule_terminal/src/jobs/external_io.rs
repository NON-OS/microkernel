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

//! Moving the output of a running program to the screen, bounded a tick. Its
//! stdin goes the other way through `stdin_queue`.

use nonos_libc::slice::bytes::proc_output_into;

use super::box_hold::BoxHold;
use super::capture::Capture;
use super::external_route::route;
use crate::command::output::Output;

/// Output taken from a program in one tick. At 256 bytes a tick a program
/// printing fast is read at about 8 KiB a second; this keeps a frame
/// bounded while letting a build log or a scan scroll at full speed.
pub(super) const TICK_BUDGET: usize = 64 * 1024;
/// The time a tick may give to it, whatever the bytes: on a slow machine
/// 64 KiB of short lines takes longer to draw than a tick, and the frame and
/// Ctrl+C would wait behind them. Looked at every `CHECK_READS` reads.
pub(super) const TICK_MS: i64 = 8;
pub(super) const CHECK_READS: usize = 16;
/// Messages read and dropped from a killed program, at most: four times what
/// an inbox holds by default, and a bound whatever the kernel answers.
const DISCARD_MAX: usize = 4096;

pub(super) fn drain_remaining(
    pid: u32,
    mut capture: Option<&mut Capture>,
    mut boxed: Option<&mut BoxHold>,
    out: &mut Output<'_>,
    buf: &mut [u8; 256],
) {
    /* Output bound for a file, or ahead of the report of a boxed run, is all
     * taken now, up to four times what an inbox holds: what is left after
     * the job ends is never read. The screen keeps its per-tick bound. */
    let all = capture.is_some() || boxed.is_some();
    let budget = if all { DISCARD_MAX * buf.len() } else { TICK_BUDGET };
    let mut taken = 0;
    while taken < budget {
        let m = proc_output_into(pid, &mut buf[..]);
        if m <= 0 {
            break;
        }
        let m = (m as usize).min(buf.len());
        route(&buf[..m], capture.as_deref_mut(), boxed.as_deref_mut(), out);
        taken += m;
    }
}

/// Read what a killed program had written and not yet shown, and drop it.
/// The kernel keeps the output of a dead program until its parent reads it dry;
/// the words of a chat should not wait there for a reader that is not coming.
/// Output dropped, but for the report frames of a boxed run, which are kept.
pub(super) fn discard_output(pid: u32, mut boxed: Option<&mut BoxHold>) {
    let mut buf = [0u8; 256];
    for _ in 0..DISCARD_MAX {
        let n = proc_output_into(pid, &mut buf[..]);
        if n <= 0 {
            break;
        }
        if let Some(hold) = boxed.as_deref_mut() {
            hold.take(&buf[..(n as usize).min(buf.len())]);
        }
    }
}
