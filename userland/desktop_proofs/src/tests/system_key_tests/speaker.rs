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
//! the service only then; none while nothing plays; what a volume key left;
//! and its waves, none muted, one to half, two past it.

use std::cell::Cell;

use super::rig::{said, v};
use crate::shell_system_keys::volume::{speaker, speaker_after, waves, Heard};
use nonos_audio_proto::{OUTPUT_NOT_ANSWERING, OUTPUT_NO_DEVICE, OUTPUT_READY, VOLUME_MAX};

#[test]
fn a_playing_output_shows_the_volume_the_service_keeps() {
    for volume in [v(0, false), v(45, false), v(VOLUME_MAX, false), v(80, true)] {
        assert_eq!(speaker(OUTPUT_READY, || Some(volume)), Some(volume));
    }
    assert_eq!(speaker(OUTPUT_READY, || None), None, "a service that did not answer");
}

#[test]
fn an_output_not_playing_shows_no_speaker_and_is_not_asked() {
    for code in [OUTPUT_NO_DEVICE, OUTPUT_NOT_ANSWERING, 2, 3, 4, 5, 6] {
        let asked = Cell::new(false);
        let shown = speaker(code, || {
            asked.set(true);
            Some(v(50, false))
        });
        assert_eq!(shown, None, "code {code}");
        assert!(!asked.get(), "code {code}: the volume is asked only while it plays");
    }
}

#[test]
fn a_volume_key_leaves_what_the_service_said() {
    assert_eq!(speaker_after(Heard::Playing(v(35, false))), Some(v(35, false)));
    assert_eq!(speaker_after(Heard::Playing(v(35, true))), Some(v(35, true)));
    assert_eq!(speaker_after(Heard::NoOutput(None)), None);
    assert_eq!(speaker_after(Heard::NoOutput(Some(OUTPUT_NO_DEVICE))), None);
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
fn the_speakers_tooltip_is_the_volume_notice() {
    // render/topbar/tip.rs says the speaker as the volume notice says it.
    assert_eq!(said(Heard::Playing(v(30, false))), "Volume 30%");
    assert_eq!(said(Heard::Playing(v(80, true))), "Muted");
}
