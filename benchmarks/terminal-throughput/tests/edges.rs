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

//! The workloads at their edges: the streams start with bytes pinned here,
//! so a change to the generator shows before any figure is compared with
//! one an older stream gave; a stream of several pty reads is read whole;
//! the scroll region leaves the rows above it blank; every coloured line
//! ends by resetting the colour; and the ranks are the upper median, the
//! lowest and the highest.

use terminal_throughput::{feed_timed, spread, workload, CHUNK};

fn bytes(name: &str, size: usize) -> Vec<u8> {
    let (_, step) = workload::WORKLOADS.iter().find(|(w, _)| *w == name).unwrap();
    workload::generate(*step, size)
}

#[test]
fn the_streams_start_with_their_pinned_bytes() {
    assert!(bytes("dense ascii", 1).starts_with(b"HIS*5LyGxd'UP~q+y/${:r:p"));
    assert!(bytes("scroll region", 1).starts_with(b"\x1b[5;35r\x1b[35;1HHIS*5LyGxd"));
    assert!(bytes("sgr churn", 1).starts_with(b"\x1b[38;5;46;48;5;139mS\x1b[38"));
    assert!(bytes("cursor motion", 1).starts_with(b"\x1b[31;92HS\x1b[11;62HL"));
}

#[test]
fn a_stream_of_several_reads_is_read_whole() {
    let b = bytes("dense ascii", 3 * CHUNK + 5);
    let (t, _) = feed_timed(&b);
    let last = b[..b.len() - 2].rsplit(|&c| c == b'\n').next().unwrap();
    assert_eq!(
        t.row_text(workload::ROWS - 2).trim_end(),
        std::str::from_utf8(last).unwrap().trim_end()
    );
}

#[test]
fn the_scroll_region_leaves_the_rows_above_it_blank() {
    let (t, _) = feed_timed(&bytes("scroll region", 1 << 16));
    for row in 0..4 {
        assert!(t.row_text(row).trim().is_empty(), "row {row}: {}", t.row_text(row));
    }
}

#[test]
fn every_coloured_line_resets_the_colour() {
    let b = bytes("sgr churn", 1 << 16);
    let ends = b.windows(2).filter(|w| w == b"\r\n").count();
    assert_eq!(b.windows(6).filter(|w| w == b"\x1b[0m\r\n").count(), ends);
}

#[test]
fn the_ranks_are_the_upper_median_and_the_ends() {
    assert_eq!(spread(vec![5.0, 1.0, 3.0, 2.0]), (3.0, 1.0, 5.0));
    assert_eq!(spread(vec![7.0]), (7.0, 7.0, 7.0));
}
