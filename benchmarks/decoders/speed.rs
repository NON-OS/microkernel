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

//! The decoder speed harness of benchmarks/decoders: the PNG, JPEG, WebP,
//! SVG and font paths of the browser on fixed inputs, each the median of
//! many runs, printed as `SPEED <case> <ns>`. run.py copies it into the
//! tests of capsule_browser_proofs in each tree it compares and points
//! DECODER_SPEED_INPUTS at one directory of inputs, so both trees decode
//! the same bytes.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use capsule_browser_proofs::browser::fonts::{clear, family_key, ingest_font};
use capsule_browser_proofs::browser::image::decode::{decode_body, natural};
use nonos_toolkit::font::ttf::{clear_glyph_cache, draw_text_with, FontRef};

fn read(name: &str) -> Vec<u8> {
    let dir = std::env::var("DECODER_SPEED_INPUTS").expect("DECODER_SPEED_INPUTS names the inputs");
    let path = PathBuf::from(dir).join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn median(mut v: Vec<u128>) -> u128 {
    v.sort_unstable();
    v[v.len() / 2]
}

/// Three runs to warm up, then the median of `runs` more.
fn time<F: FnMut()>(name: &str, runs: usize, mut f: F) {
    for _ in 0..3 {
        f();
    }
    let mut v = Vec::with_capacity(runs);
    for _ in 0..runs {
        let t = Instant::now();
        f();
        v.push(t.elapsed().as_nanos());
    }
    println!("SPEED {name} {}", median(v));
}

fn image(name: &str, runs: usize, bytes: Vec<u8>) {
    let nat = natural(&bytes).unwrap_or((512, 512));
    time(name, runs, || {
        let d = decode_body(black_box(&bytes), nat).expect("decodes");
        black_box(d.px.len());
    });
}

/// 400 dashed open paths of 50 segments: the outline and dash work.
fn dashed_paths() -> Vec<u8> {
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"512\" height=\"512\" viewBox=\"0 0 512 512\">",
    );
    for i in 0..400 {
        s.push_str(&format!(
            "<path fill=\"none\" stroke=\"#06c\" stroke-dasharray=\"6 3\" d=\"M{i} 0"
        ));
        for j in 0..50 {
            s.push_str(&format!(" L{} {}", (i * 7 + j * 13) % 512, j * 10));
        }
        s.push_str("\"/>");
    }
    s.push_str("</svg>");
    s.into_bytes()
}

/// A group of 60 translucent curves used five times: parse, flatten, fill.
fn filled_curves() -> Vec<u8> {
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"512\" height=\"512\" viewBox=\"0 0 512 512\"><defs><g id=\"c\">",
    );
    for i in 0..60 {
        s.push_str(&format!(
            "<path fill=\"#c30\" fill-opacity=\"0.3\" d=\"M{} {} q40 -60 80 0 t80 0 t80 0 z\"/>",
            i * 3,
            i * 8
        ));
    }
    s.push_str("</g></defs>");
    for k in 0..5 {
        s.push_str(&format!("<use href=\"#c\" x=\"{}\" y=\"{}\"/>", k * 20, k * 15));
    }
    s.push_str("</svg>");
    s.into_bytes()
}

#[test]
fn decoder_speed() {
    image("png_desktop_1600x1000", 15, read("screenshots/desktop.png"));
    image("png_banner_2000x666", 15, read("assets/banner.png"));
    image("jpeg_setup", 15, read("nonos-bootloader/assets/art/source/setup.jpg"));
    image("webp_lossy", 400, read("userland/capsule_browser_proofs/fixtures/img/lossy.webp"));
    image("webp_lossless", 400, read("userland/capsule_browser_proofs/fixtures/img/lossless.webp"));
    image("svg_boot_steps", 15, read("docs/media/diagram-boot-steps.svg"));
    image("svg_market_logo", 30, read("userland/capsule_market/logos/nnn.svg"));
    image("svg_dashed_paths", 15, dashed_paths());
    image("svg_filled_curves_use", 15, filled_curves());

    let ttf = read("userland/toolkit/assets/fonts/NotoSans-Regular.ttf");
    let font = FontRef::try_from_slice(&ttf).expect("a face");
    let text = "The quick brown fox jumps over the lazy dog 0123456789. ".repeat(6);
    let (w, h) = (1600u32, 200u32);
    let mut buf = vec![0u32; (w * h) as usize];
    for px in [14.0f32, 48.0, 160.0] {
        time(&format!("font_raster_{px}px"), 25, || {
            clear_glyph_cache();
            buf.iter_mut().for_each(|p| *p = 0);
            draw_text_with(
                &font,
                &mut buf,
                w as usize,
                w,
                h,
                4,
                4,
                black_box(&text),
                0xff10_2030,
                px,
            );
            black_box(buf[0]);
        });
    }

    let woff2 = read("userland/capsule_browser_proofs/fixtures/fonts/JetBrainsMono-Regular.woff2");
    let key = family_key("decoder speed woff2");
    time("woff2_jetbrains_install", 25, || {
        clear();
        assert!(ingest_font(key, black_box(woff2.clone())));
    });
}
