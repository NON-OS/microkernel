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
//! How much of a video was watched, as its progress bar draws it: nothing
//! for a video of no known length or never started, the share in thousandths
//! otherwise, and all of it, never more, once play passed the end, up to
//! the longest length an AVI header can give.

use apps_proofs::catalog::media::MediaItem;

fn at(duration_ms: i64, resume_ms: i64) -> u32 {
    let mut m = MediaItem::from_path("/Movies/a.avi").expect("an avi");
    (m.duration_ms, m.resume_ms) = (duration_ms, resume_ms);
    m.permille()
}

#[test]
fn a_video_of_no_known_length_or_never_started_shows_nothing() {
    assert_eq!(at(0, 5_000), 0, "no length: nothing, and no division by it");
    assert_eq!(at(-1, 5_000), 0);
    assert_eq!(at(60_000, 0), 0, "never started");
}

#[test]
fn the_share_watched_is_in_thousandths_and_stops_at_all_of_it() {
    assert_eq!(at(60_000, 15_000), 250);
    assert_eq!(at(60_000, 60_000), 1000);
    assert_eq!(at(60_000, 90_000), 1000, "past the end is all of it");
    // The longest an AVI header can say: every frame count at every frame
    // length, as the probe works it out.
    let longest = (u32::MAX as u64 * u32::MAX as u64 / 1000) as i64;
    assert_eq!(at(longest, longest), 1000, "the longest a file can say still fits");
}
