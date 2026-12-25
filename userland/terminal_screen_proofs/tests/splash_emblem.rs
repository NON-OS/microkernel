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

//! The splash's emblem, the NØNOS logo, must not change by one pixel. It is
//! drawn 200 logical pixels high, so 200 to 800 pixels at the 1x to 4x
//! scales, a step of 50 for each quarter. GOLDEN holds what it drew at each
//! of those sizes over each profile's background, before its covers were
//! counted a row at a time: an FNV-1a hash of its pixels, ARGB with 0 clear,
//! low byte first. The covers are also held to the shape pixel by pixel, at
//! the smaller sizes and over a background no profile has.

use demo_screen_proofs::emblem_probe::{drawn, shaded};

const GOLDEN: [(u32, u32, u64); 52] = [
    (200, 0x07090B, 0x3E210365FB9455C5),
    (200, 0x0B0E12, 0xE6296B2F944DE071),
    (200, 0xFFFFFF, 0xA6EFBBE56B3460DB),
    (200, 0x000308, 0x0B8A0E8BE0D48D02),
    (250, 0x07090B, 0x042E0916771A4A20),
    (250, 0x0B0E12, 0x3C652078B345C48C),
    (250, 0xFFFFFF, 0xDAAA153A3A5EA4E1),
    (250, 0x000308, 0x35ABBB8DB7D3576E),
    (300, 0x07090B, 0x6934E977C5DE8056),
    (300, 0x0B0E12, 0x243B61E300E9372F),
    (300, 0xFFFFFF, 0x6D92E58F182893D0),
    (300, 0x000308, 0x1BC75C5FFC1951CE),
    (350, 0x07090B, 0xF6135C01AF5DCE5C),
    (350, 0x0B0E12, 0xF426F7FCB60BFD3C),
    (350, 0xFFFFFF, 0x61564FC80F56195E),
    (350, 0x000308, 0x76410A7DECD3B0A8),
    (400, 0x07090B, 0x889650A727A94D20),
    (400, 0x0B0E12, 0x2188E27052C47A0D),
    (400, 0xFFFFFF, 0x91A27E76994802E5),
    (400, 0x000308, 0xFDCF7065E08873BD),
    (450, 0x07090B, 0x941A92E158116F3B),
    (450, 0x0B0E12, 0x46B0453BB29ABEC4),
    (450, 0xFFFFFF, 0x58E92C89189D20CA),
    (450, 0x000308, 0x1DFB36A3C96D7381),
    (500, 0x07090B, 0x3AA4B07E8184916C),
    (500, 0x0B0E12, 0x4F3D9BD38A21B6F0),
    (500, 0xFFFFFF, 0xE70AE4161412D498),
    (500, 0x000308, 0x710F9E5CD44FA445),
    (550, 0x07090B, 0xC2EBD8A25BA08080),
    (550, 0x0B0E12, 0xEF84F767D59C2B1F),
    (550, 0xFFFFFF, 0xCB8EE2128A28FFCE),
    (550, 0x000308, 0x5F235CF457D0EC1E),
    (600, 0x07090B, 0x24BAA86E75F19FB0),
    (600, 0x0B0E12, 0xE2A884F901F508E1),
    (600, 0xFFFFFF, 0xBB58B4868186C5BA),
    (600, 0x000308, 0x0CC052568C7A914E),
    (650, 0x07090B, 0x5ACA4A5D614A98E9),
    (650, 0x0B0E12, 0xAD50D245F593424E),
    (650, 0xFFFFFF, 0x6EF066D9EFB86957),
    (650, 0x000308, 0x58F4465ABAA77A1B),
    (700, 0x07090B, 0x3D0360D99E99A90E),
    (700, 0x0B0E12, 0xF2C582E46E03D504),
    (700, 0xFFFFFF, 0x0A58771C5AE33BC4),
    (700, 0x000308, 0xD5F2E2BA9EA6F0B9),
    (750, 0x07090B, 0xE84E92F005437B79),
    (750, 0x0B0E12, 0x11F4098610B53C4C),
    (750, 0xFFFFFF, 0xB878740C7DAE4FCF),
    (750, 0x000308, 0x570889E57F919EEC),
    (800, 0x07090B, 0x3D3253C8860B8E71),
    (800, 0x0B0E12, 0x83A653F7A170D100),
    (800, 0xFFFFFF, 0x6566199B55846776),
    (800, 0x000308, 0xDCACBC97DD6680CC),
];

fn fnv(px: &[u32]) -> u64 {
    px.iter()
        .flat_map(|p| p.to_le_bytes())
        .fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01B3))
}

#[test]
fn the_emblem_is_the_golden_at_every_size_it_is_drawn() {
    let sizes: Vec<u32> = (4..=16).map(|quarters| (200 * quarters + 2) / 4).collect();
    for &h in &sizes {
        assert_eq!(GOLDEN.iter().filter(|g| g.0 == h).count(), 4, "{h} high");
    }
    let changed: Vec<String> = GOLDEN
        .iter()
        .filter(|&&(h, bg, hash)| fnv(&drawn(h, bg)) != hash)
        .map(|(h, bg, _)| format!("{h} high over {bg:06x}"))
        .collect();
    assert!(changed.is_empty(), "the emblem changed: {changed:?}");
}

#[test]
fn every_pixel_is_shaded_as_the_shape_shades_it() {
    for h in [200, 250, 300] {
        for bg in [0x07_090B, 0xFF_FFFF, 0x3A_5F_2C] {
            let (rows, shape) = (drawn(h, bg), shaded(h, bg));
            let apart = rows.iter().zip(&shape).filter(|(a, b)| a != b).count();
            assert_eq!(rows.len(), shape.len());
            assert_eq!(apart, 0, "{h} high over {bg:06x}: {apart} pixels apart");
        }
    }
}
