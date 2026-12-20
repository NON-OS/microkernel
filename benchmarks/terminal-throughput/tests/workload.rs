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

//! The workloads are the same bytes on every run, and each one, fed to the
//! terminal the throughput times, leaves the screen it should: so a fast
//! figure can never come from a stream the parser threw away.

use terminal_throughput::{feed_timed, line, workload};

fn bytes(name: &str, size: usize) -> Vec<u8> {
    let (_, step) = workload::WORKLOADS.iter().find(|(w, _)| *w == name).unwrap();
    workload::generate(*step, size)
}

#[test]
fn every_workload_is_the_same_bytes_each_time() {
    for (what, step) in workload::WORKLOADS {
        let (a, b) = (workload::generate(step, 1 << 16), workload::generate(step, 1 << 16));
        assert_eq!(a, b, "{what}");
        assert!(a.len() >= 1 << 16, "{what}");
    }
}

#[test]
fn dense_ascii_scrolls_its_last_line_onto_the_screen() {
    let b = bytes("dense ascii", 1 << 16);
    let (t, _) = feed_timed(&b);
    let last = b[..b.len() - 2].rsplit(|&c| c == b'\n').next().unwrap();
    let last = std::str::from_utf8(last).unwrap();
    assert_eq!(t.row_text(workload::ROWS - 2).trim_end(), last.trim_end());
    assert!(t.history_len() > 0, "the text never scrolled");
}

#[test]
fn unicode_is_valid_and_lands_wide() {
    let b = bytes("unicode", 1 << 16);
    let text = std::str::from_utf8(&b).expect("the unicode workload is UTF-8");
    let (t, _) = feed_timed(&b);
    let row = t.row_text(workload::ROWS - 2);
    assert!(row.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)), "{row}");
    assert!(text.contains('\u{301}'));
}

#[test]
fn colour_motion_and_region_streams_draw_cells() {
    for name in ["sgr churn", "cursor motion", "scroll region"] {
        let (t, _) = feed_timed(&bytes(name, 1 << 16));
        let drawn: usize = t.screen_text().iter().map(|r| r.trim().len()).sum();
        assert!(drawn > workload::COLS, "{name}: {drawn} cells drawn");
    }
}

#[test]
fn line_has_its_shape() {
    let l = line("dense ascii", 8, 5, (412.34, 400.0, 420.06));
    assert_eq!(l, "VT throughput dense ascii: mib_s=412.3 min=400.0 max=420.1 bytes=8 reps=5");
}
