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

//! A decode waits for the codec at most `DECODE_WAIT_MS`, and one with no
//! answer in time is told to the person apart from a codec that answered
//! with a failure: in the status line of the image, and once over the red
//! tiles of the gallery, as every tile fails the same way then.

use image_viewer_screen_proofs::viewer::decode::{DECODE_WAIT_MS, NO_ANSWER};
use image_viewer_screen_proofs::viewer::says::{decode_reason, decoder_trouble};

#[test]
fn a_decode_with_no_answer_in_time_says_so_in_the_window() {
    assert_eq!(DECODE_WAIT_MS, 30_000);
    assert_eq!(decode_reason(NO_ANSWER), "the image decoder did not answer in 30 s");
    assert_ne!(decode_reason(NO_ANSWER), decode_reason("codec call failed"));
    assert_eq!(
        decoder_trouble(NO_ANSWER),
        Some(decode_reason(NO_ANSWER)),
        "the decoder's, not a file's"
    );
}
