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
//! The street of the terminal as the terminal draws it, rendered on the host:
//! the world (nonos_scene) in 5 by 10 cells at 1920x1080 (the terminal
//! default font size there), each cell its
//! two square pixels of the picture and any glyph over them, then graded
//! in glacier (the default look of the terminal, capsule_terminal world/look.rs)
//! and in the colours of the street. The terminal draws glyphs in its
//! monospace face; here they are the 3x5 pixel font of the scene, the one
//! difference.
//!
//! `cargo run --release --example terminal_street -- <dir>` writes
//! terminal-glacier-street-1920x1080.ppm and terminal-street-1920x1080.ppm.

use std::io::Write;

use nonos_toolkit::design::city_theme::GLACIER;

#[path = "../../nonos_scene/src/font_glyphs.rs"]
mod glyphs;

const CELL: (usize, usize) = (5, 10);
const SIZE: (usize, usize) = (1920, 1080);
/// The ink of the terminal where the cells do not reach (world/paint.rs).
const INK: u32 = 0x000a_0b0d;

fn rgb(c: [u8; 3]) -> u32 {
    u32::from_be_bytes([0, c[0], c[1], c[2]])
}

fn street(grade: bool) -> Vec<u32> {
    let (cols, rows) = (SIZE.0 / CELL.0, SIZE.1 / CELL.1);
    let mut world = nonos_scene::Renderer::new(cols, rows);
    let inputs = nonos_scene::Inputs {
        windows: [1.0, 0.8, 0.4, 1.0, 0.6, 1.0],
        lamps: [1.0, 0.6],
        release: 0,
        cpu: 0.6,
        jobs: 1,
        apps: 2,
        net: 2,
    };
    let mut cells = Vec::new();
    for _ in 0..40 {
        cells = world.frame(&inputs, 0.1).to_vec();
    }
    let ink = |c: u32| if grade { GLACIER.ink(c) } else { c };
    let mut px = vec![ink(INK); SIZE.0 * SIZE.1];
    for (i, c) in cells.iter().enumerate() {
        let (x0, y0) = (i % cols * CELL.0, i / cols * CELL.1);
        for y in 0..CELL.1 {
            let colour = ink(rgb(c.px[y * 2 / CELL.1]));
            px[(y0 + y) * SIZE.0 + x0..(y0 + y) * SIZE.0 + x0 + CELL.0].fill(colour);
        }
        let bits = glyphs::glyph(c.ch);
        for (r, col) in (0..5).flat_map(|r| (0..3).map(move |col| (r, col))) {
            if bits >> (r * 3 + col) & 1 == 1 {
                px[(y0 + 2 + r) * SIZE.0 + x0 + 1 + col] = ink(rgb(c.rgb));
            }
        }
    }
    px
}

fn ppm(path: &std::path::Path, px: &[u32]) {
    let mut out = format!("P6\n{} {}\n255\n", SIZE.0, SIZE.1).into_bytes();
    for &p in px {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    std::fs::File::create(path).and_then(|mut f| f.write_all(&out)).expect("written");
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("an output directory"));
    std::fs::create_dir_all(&dir).expect("the directory");
    ppm(&dir.join("terminal-glacier-street-1920x1080.ppm"), &street(true));
    ppm(&dir.join("terminal-street-1920x1080.ppm"), &street(false));
}
