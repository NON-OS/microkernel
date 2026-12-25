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

//! The bar's speaker: the volume in force while the output plays, asked of
//! the service only then; struck through where the service says nothing
//! can play, "No sound device" where none was found; nothing while the
//! service does not answer; what a volume key left; and its waves.

use std::cell::Cell;

use super::rig::v;
use crate::shell_system_keys::volume::{
    speaker, speaker_after, speaker_words, waves, Heard, Speaker,
};
use nonos_audio_proto::{
    OUTPUT_HDMI_ONLY, OUTPUT_NEEDS_SOF, OUTPUT_NOT_ANSWERING, OUTPUT_NO_DEVICE, OUTPUT_READY,
    VOLUME_MAX,
};

fn words(s: Speaker) -> String {
    let mut out = [0u8; 72];
    let n = speaker_words(s, &mut out);
    String::from_utf8(out[..n].to_vec()).unwrap()
}

#[test]
fn a_playing_output_shows_the_volume_the_service_keeps() {
    for volume in [v(0, false), v(45, false), v(VOLUME_MAX, false), v(80, true)] {
        assert_eq!(speaker(OUTPUT_READY, || Some(volume)), Some(Speaker::Playing(volume)));
    }
    assert_eq!(speaker(OUTPUT_READY, || None), None, "a service that did not answer");
}

#[test]
fn an_output_that_cannot_play_is_struck_through_and_not_asked_its_volume() {
    for code in [OUTPUT_NO_DEVICE, OUTPUT_NEEDS_SOF, 3, OUTPUT_HDMI_ONLY, 5, 6] {
        let asked = Cell::new(false);
        let shown = speaker(code, || {
            asked.set(true);
            Some(v(50, false))
        });
        assert_eq!(shown, Some(Speaker::Silent(code)), "code {code}");
        assert!(!asked.get(), "code {code}: the volume is asked only while it plays");
    }
}

#[test]
fn a_service_that_does_not_answer_shows_no_speaker() {
    assert_eq!(speaker(OUTPUT_NOT_ANSWERING, || Some(v(50, false))), None);
    assert_eq!(speaker_after(Heard::NoOutput(None)), None);
}

#[test]
fn a_volume_key_leaves_what_the_service_said() {
    assert_eq!(speaker_after(Heard::Playing(v(35, false))), Some(Speaker::Playing(v(35, false))));
    assert_eq!(speaker_after(Heard::Playing(v(35, true))), Some(Speaker::Playing(v(35, true))));
    assert_eq!(
        speaker_after(Heard::NoOutput(Some(OUTPUT_NO_DEVICE))),
        Some(Speaker::Silent(OUTPUT_NO_DEVICE))
    );
}

#[test]
fn the_waves_follow_the_level_and_mute_takes_them_all() {
    assert_eq!(waves(v(0, false)), 0);
    assert_eq!(waves(v(1, false)), 1);
    assert_eq!(waves(v(50, false)), 1);
    assert_eq!(waves(v(51, false)), 2);
    assert_eq!(waves(v(VOLUME_MAX, false)), 2);
    for level in 0..=VOLUME_MAX {
        assert_eq!(waves(v(level, true)), 0, "muted at {level}");
        assert!(waves(v(level, false)) >= waves(v(level.saturating_sub(1), false)));
    }
}

#[test]
fn the_speakers_tooltip_says_the_volume_or_why_nothing_plays() {
    assert_eq!(words(Speaker::Playing(v(30, false))), "Volume 30%");
    assert_eq!(words(Speaker::Playing(v(80, true))), "Muted");
    assert_eq!(words(Speaker::Silent(OUTPUT_NO_DEVICE)), "No sound device");
    assert_eq!(words(Speaker::Silent(OUTPUT_HDMI_ONLY)), "No sound output: HDMI audio only");
    for code in 1..=6 {
        let text = words(Speaker::Silent(code));
        assert!(text.starts_with("No sound"), "{code}: {text}");
        assert!(text.len() <= 72, "{code}: fits the tooltip");
    }
}
