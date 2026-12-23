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

//! The window of a firmware plane (NKA-2026-110): over widths, heights and
//! strides on both sides of a row, a plane is taken only when its stride
//! holds a row, and then every row it copies lies in the window mapped;
//! the audit plane of stride 64 and width 8192 is refused.

use crate::engine::plane_window::plane_window;

const FIRMWARE: &str = include_str!("../../../capsule_driver_intel_display/src/setup/firmware.rs");

#[test]
fn every_row_lies_in_the_window_of_every_plane_taken() {
    for width in [0u32, 1, 2, 63, 64, 1024, 1920, 4095, 4096, 8192] {
        for rows in [0u32, 1, 2, 3, 767, 1080] {
            let row = u64::from(width) * 4;
            for stride in [
                0,
                4,
                64,
                row.saturating_sub(4) as u32,
                row as u32,
                row as u32 + 4,
                row as u32 + 4096,
                1 << 16,
            ] {
                let got = plane_window(width, rows, stride);
                let ok = width > 0 && rows > 0 && u64::from(stride) >= row;
                assert_eq!(got.is_some(), ok, "{width}x{rows} stride {stride}");
                let Some(len) = got else { continue };
                assert_eq!(len % 4096, 0);
                for y in 0..u64::from(rows) {
                    assert!(
                        y * u64::from(stride) + row <= len,
                        "{width}x{rows} stride {stride} row {y}"
                    );
                }
                assert!(
                    len < u64::from(rows - 1) * u64::from(stride) + row + 4096,
                    "no more than a page past the last row"
                );
            }
        }
    }
}

#[test]
fn the_audit_plane_is_refused() {
    assert_eq!(plane_window(8192, 1080, 64), None);
    assert_eq!(
        plane_window(1920, 1080, 7680),
        Some((1079 * 7680 + 7680u64).next_multiple_of(4096))
    );
}

#[test]
fn the_firmware_copy_maps_the_window_the_rule_gives() {
    let rule = FIRMWARE.find("let Some(len) = plane_window(plane.width, plane.height, plane.stride) else { return false };").expect("the rule");
    let map = FIRMWARE.find("maps::aperture(h, off, len)").expect("the map");
    assert!(rule < map);
    assert!(!FIRMWARE.contains("plane.stride as u64 * rows as u64"));
}
