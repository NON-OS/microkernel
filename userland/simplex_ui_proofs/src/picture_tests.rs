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

//! A picture's preview, decoded within its limits: real PNG and JPEG files
//! show their pixels; a side past MAX_SIDE, more pixels than MAX_PIXELS or a
//! URI past PREVIEW_MAX is too large, said before anything is allocated; a
//! cut, mangled or foreign file is said as unreadable; and a picture is
//! drawn at its own size or smaller, its shape kept.

use crate::proto::picture::{
    base64, fit, picture, Picture, MAX_PIXELS, MAX_SIDE, PREVIEW_MAX, TOO_LARGE, UNREADABLE,
};

/// A 4 x 3 PNG, red, its first pixel blue.
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAQAAAADCAIAAAA7ljmRAAAAHElEQVR4nE3GoQEAAAgDIOb/P8+oJEIrQOrMuwVgQwMDjJ13DQAAAABJRU5ErkJggg==";
/// An 8 x 8 JPEG, green.
const JPG: &str = "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAIBAQEBAQIBAQECAgICAgQDAgICAgUEBAMEBgUGBgYFBgYGBwkIBgcJBwYGCAsICQoKCgoKBggLDAsKDAkKCgr/2wBDAQICAgICAgUDAwUKBwYHCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgoKCgr/wAARCAAIAAgDASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9oADAMBAAIRAxEAPwD4rooor+Vz+Jz/2Q==";
/* A 600 x 600 picture has each side within MAX_SIDE and more pixels than
 * MAX_PIXELS. */
const _: () = assert!(600 * 600 > MAX_PIXELS && 600 <= MAX_SIDE);

/// A 1025 x 1 PNG: one side past MAX_SIDE.
const PNG_LONG: &str = "iVBORw0KGgoAAAANSUhEUgAABAEAAAABCAIAAAAgriBcAAAAHElEQVR4nO3BAQEAAAgCoMz/nxsSkGwHAAB44wBgEgAIuAkHCQAAAABJRU5ErkJggg==";

fn png(body: &str) -> Picture {
    picture(&format!("data:image/png;base64,{body}"))
}

#[test]
fn base64_is_read_strictly() {
    assert_eq!(base64("aGk=").as_deref(), Some(&b"hi"[..]));
    assert_eq!(base64("aGlh").as_deref(), Some(&b"hia"[..]));
    assert_eq!(base64("aA==").as_deref(), Some(&b"h"[..]));
    assert_eq!(base64("").as_deref(), Some(&b""[..]));
    for bad in ["aGk", "aG=k", "a===", "aGk=aGk=", "aG\nk", "aGk_", "aGk-"] {
        assert_eq!(base64(bad), None, "{bad:?}");
    }
}

#[test]
fn a_png_and_a_jpeg_show_their_pixels() {
    let Picture::Shown { w, h, rgba } = png(PNG) else { panic!("{:?}", png(PNG)) };
    assert_eq!((w, h, rgba.len()), (4, 3, 4 * 3 * 4));
    assert_eq!(rgba[..4], [0, 0, 255, 255], "the first pixel is blue");
    assert_eq!(rgba[4..8], [255, 0, 0, 255], "the next is red");
    let Picture::Shown { w, h, rgba } = picture(&format!("data:image/jpg;base64,{JPG}")) else {
        panic!("jpeg")
    };
    assert_eq!((w, h, rgba.len()), (8, 8, 8 * 8 * 4));
    let (r, g, b) = (rgba[0], rgba[1], rgba[2]);
    assert!(g > r + 60 && g > b + 60, "green, {r} {g} {b}");
}

#[test]
fn too_large_is_said_before_anything_is_made() {
    assert_eq!(png(PNG_LONG), Picture::Refused(TOO_LARGE), "a side past {MAX_SIDE}");
    let square = "iVBORw0KGgoAAAANSUhEUgAAAlgAAAJYCAAAAACbDccAAAABdElEQVR4nO3BAQ0AAADCoPdPbQ43oAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAB4MoDjAAHbunWPAAAAAElFTkSuQmCC";
    assert_eq!(png(square), Picture::Refused(TOO_LARGE), "more pixels than {MAX_PIXELS}");
    let long = format!("data:image/png;base64,{}", "A".repeat(PREVIEW_MAX));
    assert_eq!(picture(&long), Picture::Refused(TOO_LARGE));
}

#[test]
fn a_cut_mangled_or_foreign_file_is_unreadable_never_a_crash() {
    let cut = &PNG[..PNG.len() / 2 / 4 * 4];
    assert_eq!(png(cut), Picture::Refused(UNREADABLE), "cut short");
    let mut flipped: Vec<u8> = super::picture_tests::PNG.bytes().collect();
    flipped[60] = if flipped[60] == b'A' { b'B' } else { b'A' };
    let flipped = String::from_utf8(flipped).unwrap();
    assert!(matches!(png(&flipped), Picture::Refused(_)), "a byte changed");
    for bad in ["", "AAAA", "aGVsbG8gd29ybGQh", "not base64!", JPG] {
        assert_eq!(png(bad), Picture::Refused(UNREADABLE), "{}", &bad[..bad.len().min(20)]);
    }
    for uri in [
        "data:image/gif;base64,R0lGODlh",
        "data:image/svg+xml;base64,PHN2Zz4=",
        "https://x/y.png",
        "",
    ] {
        assert_eq!(picture(uri), Picture::Refused(UNREADABLE), "{uri}");
    }
    for cut in 1..PNG.len() / 4 {
        let _ = png(&PNG[..cut * 4]);
    }
}

#[test]
fn a_picture_is_drawn_at_its_size_or_smaller_its_shape_kept() {
    assert_eq!(fit(4, 3, 100, 100), (4, 3));
    assert_eq!(fit(600, 300, 200, 200), (200, 100));
    assert_eq!(fit(300, 600, 200, 200), (100, 200));
    assert_eq!(fit(1000, 1, 10, 10), (10, 1));
    assert_eq!(fit(0, 0, 0, 0), (1, 1));
}
