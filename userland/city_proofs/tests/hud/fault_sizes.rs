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

//! The fault pill at every text size (hud/fault.rs). What went wrong and
//! why, with how many so far, is broken at spaces into as many lines as the
//! window's width needs, and the pill grows upward from just over the time
//! slider, inside the window. No word of it is lost. Where it fits on one
//! line it stands as it always has. Three frames at Larger, Very large and
//! Largest are held to one SHA-256 each. The text size is per process, so
//! the test runs itself again in a process of its own.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, Frame, Stats};
use nonos_eventlog::LogError;
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;

use super::city::fault::Fault;
use super::city::hud::fault;
use super::city::hud::style::{margin, pad, small};
use super::city::hud::{self, Hud};
use super::png;
use super::shots::slider;

const ERRORS: [LogError; 13] = [
    LogError::Truncated,
    LogError::BadMagic,
    LogError::BadVersion,
    LogError::BadHeaderLen,
    LogError::TrailingBytes,
    LogError::TextTooLong,
    LogError::BodyTooLong,
    LogError::NotUtf8,
    LogError::SeqGap,
    LogError::TimeBackwards,
    LogError::SealMismatch,
    LogError::BadValue,
    LogError::Misplaced,
];

/// Reasons as long as any the store or the painter gives, and longer: words,
/// and a word with no space in it.
const WHYS: [&str; 3] = [
    "the store has no room left for the log of this city and its last half minute of records",
    "disk full",
    "0123456789abcdef0123456789abcdef0123456789abcdef0123456789ab",
];

fn faults() -> Vec<Fault> {
    let mut out = Vec::new();
    for e in ERRORS {
        out.extend([Fault::Write(e), Fault::Fold(e), Fault::Look(e), Fault::Fork(e)]);
    }
    for why in WHYS {
        out.extend([
            Fault::Save(why),
            Fault::Recordings(why),
            Fault::Unread(why),
            Fault::Paint(why),
        ]);
    }
    out
}

fn check(w: u32, h: u32, steps: u8) {
    let say = format!("{w}x{h} size {steps}");
    let mut buf = vec![0u32; (w * h) as usize];
    let fb = PaintBuffer { pixels: &mut buf, stride_words: w, width: w, height: h };
    let room = (w - 2 * margin() - 2 * pad()) as i32;
    let slider_top = h - margin() - hud::slider::height(w);
    for f in faults() {
        for count in [1, 99] {
            let text = fault::text(f, count);
            let lines = fault::lines(&text, w);
            for line in &lines {
                assert!(fb.measure_ttf(line, small()) <= room, "{say}: {line} is cut");
            }
            let words: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
            let want: Vec<&str> = text.split_whitespace().collect();
            assert_eq!(words.concat(), want.concat(), "{say}: words lost from {text}");
            let widest = lines.iter().map(|l| fb.measure_ttf(l, small()) as u32).max().unwrap();
            let (x, y, pw, ph) = fault::rect(w, h, lines.len(), widest);
            assert!(y >= margin() && x + pw <= w - margin(), "{say}: {text}");
            assert!(y + ph <= slider_top, "{say}: {text} meets the slider");
            if fb.measure_ttf(&text, small()) <= room {
                assert_eq!(lines, vec![text.clone()], "{say}: one line given way");
            }
        }
    }
}

fn frame(steps: u8) -> Vec<u32> {
    set_steps(steps);
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let mut hud = Hud { look: "ASCII city", ..Hud::new() };
    hud.faults.raise(0, Fault::Fold(LogError::BadValue));
    hud.faults.raise(0, Fault::Unread(WHYS[0]));
    let mut px = vec![0u32; 1280 * 720];
    render(&city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: 1280, width: 1280, height: 720 };
    let live = slider(&city, Playhead::Live);
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &live, None, 0);
    px
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// A kernel's words the city could not read, with the longest reason, the
/// second fault so far, at Larger, Very large and Largest.
const GOLDEN: [&str; 3] = [
    "594b98ee5f4c694d5f4b9655b4fcc1aac725db8cbff44f7d99deeb82b3894a41",
    "dcaff98f5ccbd59da9eeb6918f8b7f41e58924d8f92d59f96ac66e202eabc521",
    "9943fdf37299cd4bdfd5c6818d6c39944031bb8ef7f6ffe47e937fef082208aa",
];

const ALONE: &str = "CITY_FAULT_SIZES_ALONE";

#[test]
fn the_fault_pill_breaks_its_words_into_lines_and_stands_over_the_slider() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name =
            "fault_sizes::the_fault_pill_breaks_its_words_into_lines_and_stands_over_the_slider";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    for steps in 0..8u8 {
        set_steps(steps);
        for (w, h) in [(1024, 768), (1280, 720), (1920, 1080)] {
            check(w, h, steps);
        }
    }
    let mut sums = Vec::new();
    for steps in [5, 6, 7] {
        let px = frame(steps);
        png::save(&format!("city_hud_fault_size{steps}_1280x720"), &px, 1280);
        sums.push(digest(&px));
    }
    set_steps(1);
    assert_eq!(sums, GOLDEN.map(String::from).to_vec(), "the three frames");
}
