// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! An MP3 frame met again at the offset it was already recorded at, as a
//! decoder that backs up re-reads it, counts once in the length.

use crate::decode::mp3_index::FrameIndex;

#[test]
fn a_frame_met_twice_counts_once() {
    let mut x = FrameIndex::default();
    x.record(0, 1152);
    x.record(0, 1152);
    x.record(417, 1152);
    x.finish();
    assert_eq!(x.total(), Some(2304));
}
