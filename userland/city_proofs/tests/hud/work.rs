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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! The view of agents at work over a real run of the forge: four agents on
//! Tide wrote, tested, reviewed and shipped a palindrome checker. Each moment
//! of the run shows the step it is at, the real code and the real verdict,
//! and is written as a picture when DEMO_SHOTS names a directory.

use city_proofs::replay_to;
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::world::caption;
use nonos_city::world::steps::{steps, Step};
use nonos_city::{render, City, Frame, Stats};

use super::city::hud::{self, Hud};
use super::png;
use super::shots::slider;

/// The run: `forge run` of benchmarks/autonomy 06-palindrome, Qwen3-0.6B on
/// Tide in every role, shipped on the first attempt.
pub const PALINDROME: &[u8] = include_bytes!("../../vectors/forge_palindrome.nevl");

pub fn shot(city: &City, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    let mut f = Frame::new(&mut px, w as usize, w, h).unwrap();
    render(city, city.t_ms, &mut f);
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let hud = Hud { replaying: Some(String::from("forge_palindrome.nevl")), ..Hud::new() };
    hud::paint(&mut fb, &hud, &Stats::of(city), city, &slider(city, Playhead::Live), None, 0);
    px
}

/// The number of records up to and including the first of `kind`.
fn through(kind: u16, nth: usize) -> usize {
    let reader = nonos_eventlog::LogReader::new(PALINDROME).unwrap();
    let mut seen = 0;
    for (i, r) in reader.enumerate() {
        if r.unwrap().head.kind == kind {
            seen += 1;
            if seen == nth {
                return i + 1;
            }
        }
    }
    panic!("the run has no record {kind:#x} number {nth}")
}

#[test]
fn the_work_view_follows_the_run_from_the_goal_to_the_ship() {
    use Step::{Done, Now, Waiting};
    let moments = [
        ("goal", through(0x0105, 1), [Done, Now, Waiting, Waiting, Waiting], "The coder is"),
        (
            "code",
            through(0x0108, 1),
            [Done, Now, Waiting, Waiting, Waiting],
            "The coder is writing",
        ),
        ("tested", through(0x0203, 1), [Done, Done, Now, Waiting, Waiting], "The tester writes"),
        ("tester", through(0x0107, 3), [Done, Done, Now, Waiting, Waiting], "The tester writes"),
        ("added", through(0x0203, 2), [Done, Done, Done, Now, Waiting], "All 2 tests passed. The"),
        ("shipped", usize::MAX, [Done; 5], "Shipped: all 2 tests passed"),
    ];
    let mut seen = Vec::new();
    for (name, n, want, says) in moments {
        let city = replay_to(PALINDROME, n).expect("the run reads");
        assert_eq!(steps(&city.work), want, "{name}");
        let said = caption(&city.work);
        assert!(said.starts_with(says), "{name}: {said}");
        let px = shot(&city, 1918, 976);
        assert!(!seen.contains(&px), "{name} looks like the moment before it");
        png::save(&format!("city_work_{name}_1918x976"), &px, 1918);
        seen.push(px);
    }
}

#[test]
fn the_work_view_shows_the_code_the_coder_wrote() {
    let city = replay_to(PALINDROME, through(0x0108, 1)).expect("the run reads");
    let coder = city.work.crew.values().find(|c| c.role == 1).expect("a coder");
    let files = nonos_city::world::written::files(&coder.said);
    assert!(!files.is_empty() && files.iter().all(|f| f.path == "src/palindrome.py"));
    let last = files.last().unwrap();
    assert!(last.whole && last.lines.contains(&"def is_palindrome(text: str) -> bool:"));
    assert_eq!(coder.tokens, 944, "the spend after its answer is charged to it");
}

#[test]
fn the_work_view_fits_four_k() {
    let city = replay_to(PALINDROME, usize::MAX).expect("the run reads");
    png::save("city_work_shipped_3836x1952", &shot(&city, 3836, 1952), 3836);
}

#[test]
fn an_empty_city_says_no_agent_has_started() {
    assert_eq!(caption(&City::new().work), "No agent has started work yet");
    assert_eq!(steps(&City::new().work), [Step::Waiting; 5]);
}
