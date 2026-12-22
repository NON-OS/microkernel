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

//! The WAV reader (decode/wav.rs, decode/wav_pcm.rs) on bytes nobody
//! vouched for, driven as the player drives it: parse, ask its info, read
//! samples into a buffer of any size, seek anywhere, rewind and read again.
//! Beyond panics and the sanitizer, it holds the reader to what the player
//! assumes: no read returns more samples than the buffer holds, and the
//! total read never passes what the data chunk holds.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../src/decode/decoder.rs"]
mod decoder;
// The source rates the player resamples, which the WAV reader accepts.
#[path = "../../src/resample.rs"]
mod resample;
#[path = "../../src/decode/wav.rs"]
mod wav;
#[path = "../../src/decode/wav_pcm.rs"]
mod wav_pcm;

use decoder::Decoder;

fuzz_target!(|data: &[u8]| {
    let (ops, file) = data.split_at(data.len().min(8));
    let Ok(mut d) = wav::WavDecoder::new(file.to_vec()) else { return };
    let (_, _, bits, data_off, data_len) = wav_pcm::parse_riff(file).expect("parsed once already");
    assert!(data_off + data_len <= file.len(), "the data chunk stays inside the file");
    let info = d.info();
    assert!(info.channels > 0 && info.rate > 0);
    let most = data_len / (bits as usize / 8);
    let mut out = vec![0i16; 1 + ops.first().map_or(0, |&b| b as usize) * 7];
    let mut total = 0;
    for &op in ops {
        match op % 4 {
            0 | 1 => {
                let n = d.next(&mut out);
                assert!(n <= out.len());
                total += n;
                assert!(total <= most, "read past the data chunk");
            }
            2 => {
                let _ = d.seek(u64::from(op) << (op % 61));
                total = 0;
            }
            _ => {
                assert!(d.rewind());
                total = 0;
            }
        }
    }
});
