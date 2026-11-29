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
//! Join.
//! A directory response is held only up to what could still inflate.

use crate::body_room::{fits, MOST};

/// response::INFLATED_MAX, the most any directory body inflates to.
const MAX_OUT: usize = 8 * 1024 * 1024;

#[test]
fn the_bound_is_inflates_ceiling_and_one_more_block_of_framing() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../capsule_net_anon/src/directory/fetch/response.rs"
    ))
    .unwrap();
    assert!(
        src.contains("pub const INFLATED_MAX: usize = 8 * 1024 * 1024;"),
        "the directory's ceiling moved"
    );
    assert!(src.contains("zlib_within(compressed, INFLATED_MAX)"), "the body is inflated under it");
}

// Stored blocks cost five bytes per 65,535 of output, plus the zlib header
// and trailer: a stream that inflates within MAX_OUT fits, with its headers,
// and the bound is not much past that.
const STORED: usize = MAX_OUT + MAX_OUT.div_ceil(65_535) * 5 + 6;
const _: () = assert!(STORED + 4096 <= MOST);
const _: () = assert!(MOST < MAX_OUT + 128 * 1024);

#[test]
fn reads_join_until_the_bound_and_none_past_it() {
    assert!(fits(0, MOST));
    assert!(fits(MOST - 1, 1));
    assert!(!fits(MOST, 1));
    assert!(!fits(MOST - 10, 11));
    assert!(fits(MOST, 0), "an empty read never fails the fetch");
    assert!(!fits(usize::MAX, 1), "no overflow");
}

#[test]
fn the_live_consensus_and_a_batch_of_microdescriptors_fit() {
    // The Tor capture as served (zlib, 829,175 bytes) and a 92 digest batch,
    // with room for any headers an authority sends.
    assert!(fits(829_175, 16 * 1024));
    assert!(fits(92 * 1_000, 16 * 1024));
}

#[test]
fn the_reader_checks_before_it_keeps() {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../capsule_net_anon/src/manager/dir_job/reading.rs"
    ))
    .unwrap();
    let check = src.find("if !fits(self.raw.len(), read) {").expect("the bound is checked");
    let keep = src.find("Step::Keep => self.raw.extend_from_slice").expect("the keep");
    assert!(check < keep);
    assert!(src.contains("Ok(more) if !fits(self.raw.len(), more) => return Progress::Fail,"));
    assert_eq!(src.matches("self.raw.extend_from_slice").count(), 2, "no unchecked keep");
}
