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

//! The baked art: every image decodes, and the decoder turns away bytes
//! that are not an image rather than reading past them.

use nonos_scene::npx::{Bad, Image};
use nonos_scene::Renderer;

#[test]
fn every_baked_image_decodes() {
    let r = Renderer::new(80, 30);
    assert!(r.broken_art().is_empty(), "art that did not decode: {:?}", r.broken_art());
}

#[test]
fn a_small_image_reads_back_exactly() {
    // 3 by 1, one frame, two colours: clear, red, red, then blue.
    let mut b = b"NPX1".to_vec();
    b.extend([3, 0, 1, 0, 1, 2, 255, 0, 0, 0, 0, 255, 0]);
    b.extend([1, 0, 1, 1, 1, 2]);
    let img = Image::read(&b).expect("decodes");
    assert_eq!((img.w, img.h, img.fw()), (3, 1, 3));
    assert_eq!(img.idx, [0, 1, 2]);
    assert_eq!(img.colour(2, true), [0, 0, 255]);
    assert_eq!(img.at(0, 5, 0), 0, "off the image is clear");
}

#[test]
fn bytes_that_are_not_an_image_are_refused() {
    assert_eq!(Image::read(b"PNG!").err(), Some(Bad::Magic));
    assert_eq!(Image::read(b"NPX1\x03\x00").err(), Some(Bad::Short));
    // Says 3 pixels, holds 2.
    let mut b = b"NPX1".to_vec();
    b.extend([3, 0, 1, 0, 1, 1, 9, 9, 9, 0, 2, 1]);
    assert_eq!(Image::read(&b).err(), Some(Bad::Size));
    // An index past the palette.
    let mut b = b"NPX1".to_vec();
    b.extend([1, 0, 1, 0, 1, 1, 9, 9, 9, 0, 1, 7]);
    assert_eq!(Image::read(&b).err(), Some(Bad::Index));
    // A run cut in half.
    let mut b = b"NPX1".to_vec();
    b.extend([1, 0, 1, 0, 1, 1, 9, 9, 9, 0, 1]);
    assert_eq!(Image::read(&b).err(), Some(Bad::Short));
}
