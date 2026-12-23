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

//! The source rates the player takes (NKA-2026-095): every rate outside
//! 8 kHz to 384 kHz is refused when the WAV is parsed and when a track is
//! opened, and over every rate it takes, one decode block of 512 frames
//! resamples to at most 512 * 48000 / rate + 1 frames.

use crate::decode::wav::WavDecoder;
use crate::resample::{rate_played, Resampler, MAX_SRC_RATE, MIN_SRC_RATE, OUT_RATE};

const MACHINE: &str = include_str!("../../capsule_audio_player/src/transport/machine.rs");
const BLOCK: usize = 512;

/// A RIFF/WAVE file of 16-bit mono at `rate`.
fn wav(rate: u32) -> Vec<u8> {
    let data = vec![0u8; 64];
    let mut v = Vec::new();
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&rate.wrapping_mul(2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&(data.len() as u32).to_le_bytes());
    v.extend_from_slice(&data);
    v
}

fn rates() -> impl Iterator<Item = u32> {
    (MIN_SRC_RATE..=MAX_SRC_RATE).step_by(997).chain([
        MIN_SRC_RATE,
        11_025,
        44_100,
        OUT_RATE,
        MAX_SRC_RATE,
    ])
}

#[test]
fn a_wav_is_taken_exactly_at_the_rates_played() {
    let edges = [0, 1, 7_999, MIN_SRC_RATE, 44_100, MAX_SRC_RATE, MAX_SRC_RATE + 1, u32::MAX];
    for rate in (0..=400_000).step_by(1_009).chain(edges) {
        assert_eq!(WavDecoder::new(wav(rate)).is_ok(), rate_played(rate), "{rate}");
        assert_eq!(rate_played(rate), (MIN_SRC_RATE..=MAX_SRC_RATE).contains(&rate), "{rate}");
    }
}

#[test]
fn one_block_resamples_within_its_bound_at_every_rate_played() {
    for rate in rates() {
        for ch in [1u8, 2] {
            let mut r = Resampler::new(rate, ch);
            let src = vec![1_000i16; BLOCK * ch as usize];
            let bound = BLOCK as u64 * u64::from(OUT_RATE) / u64::from(rate) + 1;
            for _ in 0..3 {
                let mut out = Vec::new();
                r.process(&src, &mut out);
                assert!(out.len() as u64 <= 2 * bound, "{rate} Hz {ch} ch: {} values", out.len());
            }
        }
    }
}

#[test]
fn a_track_at_a_rate_not_played_is_refused_before_it_is_opened() {
    let check = MACHINE.find("if !crate::resample::rate_played(info.rate) {").expect("the check");
    let open = MACHINE
        .find("self.resampler = Resampler::new(info.rate, info.channels);")
        .expect("the open");
    assert!(check < open);
}

#[test]
fn a_resampled_stereo_source_keeps_its_two_channels_apart() {
    let mut r = Resampler::new(44_100, 2);
    let src: Vec<i16> = (0..441).flat_map(|_| [1000i16, -1000]).collect();
    let mut out = Vec::new();
    r.process(&src, &mut out);
    assert!(out.len() > 2 && out.len() % 2 == 0);
    assert!(out.chunks(2).all(|f| f == [1000, -1000]), "left and right stay apart");
}

#[path = "audio_index_tests.rs"]
mod index_edges;
