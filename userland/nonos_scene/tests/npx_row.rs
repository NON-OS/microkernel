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

//! A frame row read as a slice gives what reading each pixel gives, on
//! every baked image and frame, and nothing off the image.

use nonos_scene::npx::Image;

fn art() -> Vec<Image> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/art/city/original");
    let mut all: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    all.retain(|p| p.extension().is_some_and(|e| e == "npx"));
    assert!(!all.is_empty());
    all.iter().map(|p| Image::read(&std::fs::read(p).unwrap()).unwrap()).collect()
}

#[test]
fn a_row_is_each_pixel_of_its_frame() {
    for img in art() {
        for frame in 0..=img.frames {
            for y in 0..=img.h {
                let row = img.row(frame, y);
                if frame == img.frames || y == img.h {
                    assert!(row.is_empty());
                    continue;
                }
                assert_eq!(row.len(), img.fw());
                for (x, &i) in row.iter().enumerate() {
                    assert_eq!(i, img.at(frame, x, y));
                }
            }
        }
    }
    assert!(Image::default().row(0, 0).is_empty());
}
