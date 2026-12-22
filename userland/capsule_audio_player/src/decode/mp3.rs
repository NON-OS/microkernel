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

//! MP3 through minimp3: the decoder the player reads samples from, a frame
//! at a time, with the frame index its first pass builds for the length
//! and for a seek that lands mid-track.

extern crate alloc;
use super::decoder::{AudioInfo, Decoder};
use super::minimp3_sys::mp3dec_t;
use super::mp3_frame::{decode_frame, empty_frame_info, new_decoder, MAX_SAMPLES};
use super::mp3_index::FrameIndex;
use alloc::boxed::Box;
use alloc::vec::Vec;

#[path = "mp3_start.rs"]
mod start;

pub struct Mp3Decoder {
    data: Vec<u8>,
    dec: Box<mp3dec_t>,
    cursor: usize,
    rate: u32,
    channels: u8,
    scratch: Vec<i16>,
    scratch_pos: usize,
    /// Each frame's offset and first sample, from the load's pass, which
    /// gives the length and lets a seek land mid-track (`mp3_index.rs`).
    index: FrameIndex,
    /// The pass has decoded through to the end of the data.
    at_end: bool,
}

impl Decoder for Mp3Decoder {
    fn info(&self) -> AudioInfo {
        AudioInfo { rate: self.rate, channels: self.channels, total_frames: self.index.total() }
    }

    fn kind(&self) -> &'static str {
        "MP3"
    }

    fn next(&mut self, out: &mut [i16]) -> usize {
        let mut pcm = [0i16; MAX_SAMPLES];
        let mut written = 0;
        while written < out.len() {
            if self.scratch_pos < self.scratch.len() {
                let take = (out.len() - written).min(self.scratch.len() - self.scratch_pos);
                out[written..written + take]
                    .copy_from_slice(&self.scratch[self.scratch_pos..self.scratch_pos + take]);
                self.scratch_pos += take;
                written += take;
                continue;
            }
            self.scratch.clear();
            self.scratch_pos = 0;
            if self.cursor >= self.data.len() {
                self.at_end = true;
                break;
            }
            let mut fi = empty_frame_info();
            let ret = decode_frame(&mut self.dec, &self.data[self.cursor..], &mut pcm, &mut fi);
            if ret > 0 {
                self.index.record(self.cursor, ret as u64);
            }
            self.cursor += fi.frame_bytes as usize;
            if ret > 0 {
                self.scratch.extend_from_slice(&pcm[..ret as usize * fi.channels as usize]);
            } else if fi.frame_bytes == 0 {
                self.at_end = true;
                break;
            }
        }
        written
    }

    fn seek(&mut self, frame: u64) -> bool {
        self.seek_to(frame)
    }

    // The first pass through ends here: what it saw is the track's length.
    fn rewind(&mut self) -> bool {
        if self.at_end {
            self.index.finish();
        }
        self.dec = new_decoder();
        self.cursor = 0;
        self.scratch.clear();
        self.scratch_pos = 0;
        true
    }
}
