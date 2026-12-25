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

//! A flood on one core: a program with a 1280 x 720 window queues a
//! thousand commits of all of it, then another program's commit of its own
//! window (its answer to a click) comes behind them. One thread serves the
//! inbox in passes as the drain does (server/runner/drain.rs), each commit
//! through the compositor's own rule (state/commit_rule.rs), each pass
//! composing its damage before the next, on the clock as it runs. Counted
//! as before, every commit counts in the batch of 16 and the other
//! program's waits 63 passes, each composing the flooder's window again;
//! as now, once the flooder is past its share (4 passes of 16) the rest are
//! passed and it is served and shown in the fifth. The last frame is the
//! same either way: nothing the flooder drew is lost.

use std::time::Instant;

use crate::commit_rule::{commit, Frame};
use crate::damage::{DamageAccumulator, Rect};
use crate::flood::{Flood, PER_WINDOW};
use crate::runner::pass_rule::passes;

use super::rig::Desk;

const BATCH: usize = 16;
const FLOODED: usize = 1000;
const A: u32 = 7;
const B: u32 = 8;

pub struct Served {
    /// Passes until B's commit was served, and its frame composed.
    pub passes: usize,
    pub us_to_b_shown: u128,
    /// Composes of A's window before B was shown.
    pub frames: usize,
    pub canvas: Vec<u32>,
}

fn desk() -> Desk {
    let mut d = Desk::new(1920, 1080);
    let a = d.window(A, 1, (0, 0), (1280, 720), 0xFF33_6699);
    let b = d.window(B, 1, (1400, 600), (400, 300), 0xFFAA_5522);
    d.scene.set_opaque(A, a, true);
    d.scene.set_opaque(B, b, true);
    d.compose(d.all());
    d
}

/// Serve the inbox; `now_rule` true counts as the drain does now.
pub fn serve(now_rule: bool) -> Served {
    let mut d = desk();
    let mut inbox: Vec<(u32, Rect)> =
        vec![(A, Rect { x: 0, y: 0, width: 1280, height: 720 }); FLOODED];
    inbox.push((B, Rect { x: 1400, y: 600, width: 400, height: 300 }));
    let (mut flood, mut damage) = (Flood::default(), DamageAccumulator::new());
    let (mut next, mut passes, mut frames) = (0, 0, 0);
    let t = Instant::now();
    let mut b_served = false;
    loop {
        passes += 1;
        let (mut served, mut passed) = (0, 0);
        while served < BATCH && passed < 1024 && next < inbox.len() {
            let (pid, r) = inbox[next];
            next += 1;
            let passing = now_rule && passes_now(&flood, pid);
            let f = Frame {
                scene: &mut d.scene,
                damage: &mut damage,
                flood: &mut flood,
                canvas: (1920, 1080),
            };
            let _ = commit(f, pid, r, t.elapsed().as_millis() as i64);
            if !now_rule {
                // Before: every commit drawn as asked, none cut short.
                flood.frame_done();
            }
            b_served |= pid == B;
            if passing {
                passed += 1;
            } else {
                served += 1;
            }
        }
        frames += 1;
        while let Some(r) = damage.drain() {
            d.compose(r);
        }
        flood.frame_done();
        if b_served {
            break;
        }
    }
    Served { passes, us_to_b_shown: t.elapsed().as_micros(), frames, canvas: d.canvas }
}

fn passes_now(flood: &Flood, pid: u32) -> bool {
    passes(true, flood.dropping(pid))
}

#[test]
fn a_flood_ahead_of_another_programs_commit_is_passed_in_one_frame() {
    let before = serve(false);
    let now = serve(true);
    assert_eq!(before.passes, (FLOODED + 1).div_ceil(BATCH), "63 passes before");
    let share = PER_WINDOW as usize / BATCH;
    assert!(now.passes <= share + 1, "served and shown in pass {}", now.passes);
    assert!(now.frames < before.frames);
    assert!(now.canvas == before.canvas, "the same last frame: nothing the flood drew is lost");
}

/// cargo test --release flood_numbers -- --ignored --nocapture
#[test]
#[ignore]
fn flood_numbers() {
    for _ in 0..2 {
        serve(true);
        serve(false);
    }
    let runs = 5;
    let (mut b, mut n) = (Vec::new(), Vec::new());
    for _ in 0..runs {
        b.push(serve(false).us_to_b_shown);
        n.push(serve(true).us_to_b_shown);
    }
    b.sort();
    n.sort();
    println!(
        "flood of {FLOODED} commits of a 1280x720 window, then one of another program's, 1 thread:"
    );
    println!(
        "  before: {} passes, {:.2} ms to the other's frame (median of {runs})",
        serve(false).passes,
        b[runs / 2] as f64 / 1000.0
    );
    println!(
        "  now:    {} passes, {:.2} ms to the other's frame (median of {runs})",
        serve(true).passes,
        n[runs / 2] as f64 / 1000.0
    );
}

/// A flood of small changes, each its own 8 x 8 square of the window drawn
/// and committed alone, all queued before the first pass: the last frame
/// holds every square, as a frame of the whole window does.
#[test]
fn a_flood_of_small_changes_loses_none_of_them() {
    let (w, h) = (640u32, 360u32);
    let mut d = Desk::new(w, h);
    let a = d.window(A, 1, (0, 0), (w, h), 0xFF00_0000);
    d.scene.set_opaque(A, a, true);
    d.compose(d.all());
    let mut inbox = Vec::new();
    for i in 0..600u32 {
        let (x, y) = ((i * 8) % w, (i * 8) / w * 8);
        let px = d.kernel.pixels(a).expect("its pixels");
        for yy in y..y + 8 {
            for xx in x..x + 8 {
                px[(yy * w + xx) as usize] =
                    0xFF00_0000 | i.wrapping_mul(2_654_435_761) & 0xFF_FFFF;
            }
        }
        inbox.push(Rect { x, y, width: 8, height: 8 });
    }
    let (mut flood, mut damage) = (Flood::default(), DamageAccumulator::new());
    let mut next = 0;
    while next < inbox.len() {
        let (mut served, mut passed) = (0, 0);
        while served < BATCH && passed < 1024 && next < inbox.len() {
            let passing = passes_now(&flood, A);
            let f = Frame {
                scene: &mut d.scene,
                damage: &mut damage,
                flood: &mut flood,
                canvas: (w, h),
            };
            let _ = commit(f, A, inbox[next], 0);
            next += 1;
            if passing {
                passed += 1;
            } else {
                served += 1;
            }
        }
        while let Some(r) = damage.drain() {
            d.compose(r);
        }
        flood.frame_done();
    }
    let shown = d.canvas.clone();
    d.compose(d.all());
    assert!(shown == d.canvas, "a square the flood drew is missing from the screen");
}
