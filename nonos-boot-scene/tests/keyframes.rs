// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The scene rendered at the keyframes of a boot. SCENE_SHOTS=dir writes
//! each as PPM.

use nonos_boot_scene::{render, Beat, Moment};

/// Fixed test bytes in place of a measurement and its signatures.
const DATA: [u8; 32] = [
    0x6f, 0x1c, 0x3a, 0x9e, 0x52, 0xd7, 0x08, 0xb4, 0x21, 0xe6, 0x7d, 0x90, 0x3f, 0xc5, 0x84, 0x1b,
    0xa2, 0x59, 0xee, 0x46, 0x0d, 0x73, 0xbc, 0x18, 0x95, 0x2a, 0xf1, 0x67, 0xd8, 0x3c, 0x40, 0xab,
];

fn frame(w: u32, h: u32, m: Moment) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    render(&mut px, w as usize, w, h, 1, &m);
    px
}

fn save(name: &str, w: u32, h: u32, px: &[u32]) {
    let Ok(dir) = std::env::var("SCENE_SHOTS") else { return };
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    px.iter().for_each(|p| out.extend_from_slice(&p.to_be_bytes()[1..]));
    std::fs::write(format!("{dir}/{name}_{w}x{h}.ppm"), out).expect("written");
}

const KEYS: [(&str, u32, Beat, u32, bool); 7] = [
    ("1_gather", 800, Beat::Firmware, 800, false),
    ("2_assembled", 1600, Beat::Firmware, 1600, false),
    ("3_signature", 2600, Beat::Signature, 330, false),
    ("4_rollback", 4200, Beat::Rollback, 300, false),
    ("5_verified", 5200, Beat::Verified, 520, false),
    ("6_refused", 5200, Beat::Refused, 0, false),
    ("7_still", 0, Beat::Signature, 0, true),
];

#[test]
fn every_keyframe_draws() {
    let (w, h) = std::env::var("SCENE_SIZE")
        .ok()
        .and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())))
        .unwrap_or((480, 270));
    for (name, t_ms, beat, since_ms, reduced) in KEYS {
        let px = frame(w, h, Moment { t_ms, beat, since_ms, reduced, data: &DATA });
        assert!(px.iter().any(|&p| p & 0x00FF_FFFF > 0x0030_3030), "{name} draws something");
        save(name, w, h, &px);
    }
}
