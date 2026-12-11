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

//! The runtime path against the reference: the frame the loader draws from
//! the packed tile beside the full renderer at the same moment, how far
//! apart they are (PSNR), and what a runtime frame costs at 1080p and 4K.
//! cargo test --release --features bake --test runtime -- --nocapture
#![cfg(feature = "bake")]

use std::time::Instant;

use nonos_boot_scene::pack::{make, pack};
use nonos_boot_scene::runtime::Runtime;
use nonos_boot_scene::tile::Tile;
use nonos_boot_scene::{render, Beat, Moment};

const DATA: [u8; 16] = [
    0x6f, 0x1c, 0x3a, 0x9e, 0x52, 0xd7, 0x08, 0xb4, 0x21, 0xe6, 0x7d, 0x90, 0x3f, 0xc5, 0x84, 0x1b,
];

fn moment(beat: Beat, t_ms: u32, since_ms: u32) -> Moment<'static> {
    Moment { t_ms, beat, since_ms, reduced: false, data: &DATA }
}

fn psnr(a: &[u32], b: &[u32]) -> f64 {
    let mut se = 0f64;
    for (p, q) in a.iter().zip(b) {
        for s in [0, 8, 16] {
            let d = ((p >> s) & 255) as f64 - ((q >> s) & 255) as f64;
            se += d * d;
        }
    }
    let mse = se / (a.len() * 3) as f64;
    10.0 * (255.0 * 255.0 / mse.max(1e-9)).log10()
}

fn save(name: &str, w: u32, h: u32, px: &[u32]) {
    let Ok(dir) = std::env::var("SCENE_SHOTS") else { return };
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    px.iter().for_each(|p| out.extend_from_slice(&p.to_be_bytes()[1..]));
    std::fs::write(format!("{dir}/{name}_{w}x{h}.ppm"), out).expect("written");
}

#[test]
fn the_runtime_frame_matches_the_reference_and_its_cost() {
    let size = std::env::var("TILE_SIZE").ok().and_then(|s| s.parse().ok()).unwrap_or(512);
    let bytes = pack(&make(size));
    println!("tile {size}: {} KiB", bytes.len() / 1024);
    let mut rt = Runtime::new(Tile::decode(&bytes).expect("decodes"));
    let (w, h) = (1920u32, 1080u32);
    for (name, m) in [
        ("signature", moment(Beat::Signature, 2600, 330)),
        ("verified", moment(Beat::Verified, 5200, 520)),
    ] {
        let mut fast = vec![0u32; (w * h) as usize];
        rt.frame(&mut fast, w as usize, w, h, &m);
        let mut full = vec![0u32; (w * h) as usize];
        render(&mut full, w as usize, w, h, &m);
        println!("{name}: PSNR {:.1} dB", psnr(&fast, &full));
        save(&format!("runtime_{name}"), w, h, &fast);
        save(&format!("reference_{name}"), w, h, &full);
    }
    for (w, h) in [(1920u32, 1080u32), (3840, 2160)] {
        let mut px = vec![0u32; (w * h) as usize];
        let mut ms: Vec<f64> = (0..30)
            .map(|i| {
                let t = Instant::now();
                rt.frame(&mut px, w as usize, w, h, &moment(Beat::Measure, 2000 + i * 16, i * 16));
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        ms.sort_by(|a, b| a.total_cmp(b));
        println!("{w}x{h}: runtime frame p50 {:.1} ms, p99 {:.1} ms", ms[15], ms[29]);
    }
}
