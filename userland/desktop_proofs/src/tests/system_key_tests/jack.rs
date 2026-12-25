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

//! Headphones in and out: the bar says where the sound moved only on a
//! change the jack sensed, on an output with speakers and a jack both, and
//! says nothing where the hardware cannot tell.

use crate::shell_system_keys::volume::jack::Moved;
use crate::shell_system_keys::volume::{
    is_jack_notice, is_volume_notice, jack_notice, jack_said_line, JackWatch, SAID_LINE_MAX,
};
use crate::toast_state::toast::TOAST_TEXT_MAX;
use nonos_audio_proto::{
    FLAG_HEADPHONE, FLAG_LINE_OUT, FLAG_PLUGGED, FLAG_SPEAKER, OUTPUT_NOT_ANSWERING,
    OUTPUT_NO_DEVICE, OUTPUT_READY,
};

const BOTH: u32 = FLAG_SPEAKER | FLAG_HEADPHONE;

fn text(moved: Moved) -> String {
    let mut out = [0u8; TOAST_TEXT_MAX];
    let n = jack_notice(moved, &mut out);
    String::from_utf8(out[..n].to_vec()).unwrap()
}

#[test]
fn the_first_reading_says_nothing_either_way() {
    for flags in [BOTH, BOTH | FLAG_PLUGGED] {
        assert_eq!(JackWatch::new().seen(OUTPUT_READY, flags), None);
    }
}

#[test]
fn plugging_in_and_out_says_where_the_sound_went_once_each() {
    let mut w = JackWatch::new();
    assert_eq!(w.seen(OUTPUT_READY, BOTH), None);
    assert_eq!(w.seen(OUTPUT_READY, BOTH | FLAG_PLUGGED), Some(Moved::ToHeadphones));
    assert_eq!(w.seen(OUTPUT_READY, BOTH | FLAG_PLUGGED), None);
    assert_eq!(w.seen(OUTPUT_READY, BOTH), Some(Moved::ToSpeakers));
    assert_eq!(w.seen(OUTPUT_READY, BOTH), None);
    // A line out beside them changes nothing.
    assert_eq!(
        w.seen(OUTPUT_READY, BOTH | FLAG_LINE_OUT | FLAG_PLUGGED),
        Some(Moved::ToHeadphones)
    );
}

#[test]
fn a_jack_that_cannot_sense_reads_unplugged_and_is_never_said() {
    // The driver reads a jack with no presence sense as unplugged, always.
    let mut w = JackWatch::new();
    for _ in 0..100 {
        assert_eq!(w.seen(OUTPUT_READY, BOTH), None);
    }
}

#[test]
fn nothing_is_said_where_the_sound_has_nowhere_to_move() {
    for flags in [FLAG_SPEAKER, FLAG_HEADPHONE, FLAG_LINE_OUT, 0] {
        let mut w = JackWatch::new();
        assert_eq!(w.seen(OUTPUT_READY, flags), None);
        assert_eq!(w.seen(OUTPUT_READY, flags | FLAG_PLUGGED), None, "{flags:#x}");
        assert_eq!(w.seen(OUTPUT_READY, flags), None, "{flags:#x}");
    }
}

#[test]
fn an_output_not_playing_forgets_the_jack_and_says_nothing() {
    for code in [OUTPUT_NO_DEVICE, OUTPUT_NOT_ANSWERING, 2, 3, 4, 5, 6] {
        let mut w = JackWatch::new();
        assert_eq!(w.seen(OUTPUT_READY, BOTH), None);
        assert_eq!(w.seen(code, BOTH | FLAG_PLUGGED), None, "code {code}");
        // Back to playing, the reading is a first one again: no stale edge.
        assert_eq!(w.seen(OUTPUT_READY, BOTH | FLAG_PLUGGED), None, "code {code}");
        assert_eq!(w.seen(OUTPUT_READY, BOTH), Some(Moved::ToSpeakers), "code {code}");
    }
}

#[test]
fn every_jack_notice_fits_a_toast_replaces_its_own_and_not_a_volume_one() {
    for moved in [Moved::ToHeadphones, Moved::ToSpeakers] {
        let mut wide = [0u8; 4 * TOAST_TEXT_MAX];
        assert!(jack_notice(moved, &mut wide) <= TOAST_TEXT_MAX, "{moved:?}");
        let t = text(moved);
        assert!(is_jack_notice(t.as_bytes()), "{t}");
        assert!(!is_volume_notice(t.as_bytes()), "{t}");
        let mut said = [0u8; SAID_LINE_MAX];
        let n = jack_said_line(t.as_bytes(), &mut said);
        let said = String::from_utf8(said[..n].to_vec()).unwrap();
        assert_eq!(said, format!("[SHELL] headphones: {t}; said on screen\n"));
    }
    assert_eq!(text(Moved::ToHeadphones), "Headphones in; sound moved to them");
    assert_eq!(text(Moved::ToSpeakers), "Headphones out; sound on the speakers");
    for other in ["Muted", "Volume 40%", "Headphones", ""] {
        assert!(!is_jack_notice(other.as_bytes()), "{other}");
    }
}
