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

//! minimp3 on bytes nobody vouched for, walked as decode/mp3.rs walks a
//! file: a frame at the cursor, the cursor moved by the frame's length,
//! until a frame of no length, with the capsule's 6668-byte decoder state.
//! Beside the sanitizer, it holds minimp3 to what the capsule assumes when
//! it slices `pcm[..ret * channels]`: at most 1152 samples a channel, one or
//! two channels, and a frame no longer than the bytes it was given.

#![no_main]

use core::ffi::c_int;
use libfuzzer_sys::fuzz_target;

const MAX_SAMPLES_PER_FRAME: usize = 2 * 1152;

#[derive(Default)]
#[repr(C)]
struct FrameInfo {
    frame_bytes: c_int,
    frame_offset: c_int,
    channels: c_int,
    hz_layer_bitrate_kbps: [c_int; 3],
}

#[repr(C, align(4))]
struct Decoder([u8; 6668]);

extern "C" {
    fn mp3dec_init(dec: *mut Decoder);
    fn mp3dec_decode_frame(
        dec: *mut Decoder,
        mp3: *const u8,
        mp3_bytes: c_int,
        pcm: *mut i16,
        info: *mut FrameInfo,
    ) -> c_int;
}

fuzz_target!(|data: &[u8]| {
    let (mut dec, mut pcm) = (Decoder([0; 6668]), [0i16; MAX_SAMPLES_PER_FRAME]);
    // SAFETY: dec is the size and alignment minimp3_sys.rs gives mp3dec_t.
    unsafe { mp3dec_init(&mut dec) };
    let mut rest = data;
    while !rest.is_empty() {
        let (mut fi, len) = (FrameInfo::default(), rest.len().min(c_int::MAX as usize) as c_int);
        // SAFETY: rest holds len bytes, pcm a whole frame of two channels.
        let ret =
            unsafe { mp3dec_decode_frame(&mut dec, rest.as_ptr(), len, pcm.as_mut_ptr(), &mut fi) };
        assert!(ret >= 0 && ret as usize <= 1152, "samples {ret}");
        assert!(fi.frame_bytes >= 0 && fi.frame_bytes <= len, "frame {} of {len}", fi.frame_bytes);
        if ret > 0 {
            assert!(fi.channels == 1 || fi.channels == 2, "channels {}", fi.channels);
            assert!(ret as usize * fi.channels as usize <= MAX_SAMPLES_PER_FRAME);
        }
        if fi.frame_bytes == 0 {
            break;
        }
        rest = &rest[fi.frame_bytes as usize..];
    }
});
