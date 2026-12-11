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
//! The three art directions of the City rendered on the host from the shipped
//! renderers, over the 16-agent recorded run: the overview in the model look
//! and in the neon look, and a street frame, each graded in each direction
//! (capsule_city city/grade.rs, tokens in nonos_toolkit design::city_theme),
//! at 1920x1080 and 3840x2160. The HUD is not drawn. Writes binary PPMs to
//! the directory given, named <direction>-<view>-<size>.ppm. Run with
//! --release: `cargo run --release --example directions -- <dir>`.

extern crate alloc;

#[path = "../../capsule_city/src/city/grade.rs"]
mod grade;

use std::io::Write;

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use city_scene::{Owner, Scene};
use nonos_city::{render, City, Frame};
use nonos_toolkit::design::city_theme::CITY_THEMES;

/// The overview in the model look, as the City draws it.
fn model(city: &City, w: usize, h: usize) -> Vec<u32> {
    let mut px = vec![0u32; w * h];
    render(city, city.t_ms, &mut Frame::new(&mut px, w, w as u32, h as u32).expect("a frame"));
    px
}

/// The overview in the neon look, or set in type (`ascii`), as
/// capsule_city city/looks.rs draws them.
fn neon(city: &City, w: usize, h: usize, ascii: bool) -> Vec<u32> {
    let k = h.div_ceil(540).max(2);
    let mut n = Neon::new();
    n.render(city, city.t_ms, (TILE * 4, TILE * 4), if ascii { 0 } else { 1 }, w / k, h / k);
    let mut px = vec![0u32; w * h];
    let off = ((w - w / k * k) / 2, (h - h / k * k) / 2);
    if ascii {
        n.present_ascii(&mut px, w, (w, h), off, k);
    } else {
        n.present(&mut px, w, (w, h), off, k);
    }
    px
}

/// A street frame, as capsule_city city/paint.rs draws Street.
fn street(city: &City, w: usize, h: usize) -> Vec<u32> {
    let k = (h / 240).max(2);
    let mut scene = Scene::new();
    scene.render(city, city.t_ms, &Owner::new(), w / k, h / k);
    let mut px = vec![0u32; w * h];
    scene.canvas.present(&mut px, w, (w, h), ((w - w / k * k) / 2, (h - h / k * k) / 2), k);
    px
}

fn ppm(path: &std::path::Path, px: &[u32], w: usize, h: usize) {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for &p in px {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    std::fs::File::create(path).and_then(|mut f| f.write_all(&out)).expect("written");
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("an output directory"));
    std::fs::create_dir_all(&dir).expect("the directory");
    let city = replay(TERMINAL16).expect("the recorded log reads");
    for (w, h) in [(1920usize, 1080usize), (3840, 2160)] {
        let views = [
            ("overview-ascii", neon(&city, w, h, true)),
            ("overview-neon", neon(&city, w, h, false)),
            ("overview-model", model(&city, w, h)),
            ("street", street(&city, w, h)),
        ];
        for theme in &CITY_THEMES {
            for (view, px) in &views {
                let mut px = px.clone();
                grade::Grade::default().apply(theme, (&mut px, w), (w as u32, h as u32), true);
                ppm(&dir.join(format!("{}-{view}-{w}x{h}.ppm", theme.key)), &px, w, h);
            }
        }
    }
}
