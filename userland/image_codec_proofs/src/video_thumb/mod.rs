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

//! The video player's thumbnail maker (capsule_video_player catalog/thumb.rs,
//! as it ships), over a stand-in frame decoder that fills the frame it is
//! given: the player's own decoder links zune-jpeg, which this crate does
//! not, and the sizes a header asks for are checked before any decode.

#[path = "../../../capsule_video_player/src/catalog/avih.rs"]
pub mod avih;

#[path = "../../../capsule_video_player/src/player/frame_size.rs"]
pub mod frame_size;

#[path = "../../../capsule_video_player/src/catalog/thumb.rs"]
pub mod thumb;

/// The stand-in at the path thumb.rs names, `crate::player::decode`.
pub mod player {
    pub mod decode {
        /// Fills the frame with a pattern of its size, as a decode of a
        /// JPEG of that size would fill it, or refuses a short buffer.
        pub struct FrameDecoder;

        impl Default for FrameDecoder {
            fn default() -> Self {
                Self::new()
            }
        }

        impl FrameDecoder {
            pub fn new() -> FrameDecoder {
                FrameDecoder
            }

            pub fn decode(
                &mut self,
                _: &[u8],
                w: u32,
                h: u32,
                out: &mut [u32],
            ) -> Result<(), &'static str> {
                let pixels = (w as usize).checked_mul(h as usize).ok_or("overflow")?;
                let px = out.get_mut(..pixels).ok_or("frame buffer too small")?;
                for (i, p) in px.iter_mut().enumerate() {
                    *p = 0xff00_0000 | i as u32;
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod avih_tests;
#[cfg(test)]
mod frame_size_tests;
#[cfg(test)]
mod tests;
