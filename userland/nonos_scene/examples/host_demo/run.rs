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

use std::io::Write;
use std::time::{Duration, Instant};

use nonos_scene::drive::Drive;
use nonos_scene::encode::Encoder;
use nonos_scene::{Inputs, Renderer};

use super::args::{depth_name, Opts};
use super::{host, keys, status};

const FRAME: Duration = Duration::from_millis(66);
const SAMPLE: Duration = Duration::from_millis(250);
/// The status line is text to read, not an animation: twice a second.
const STATUS: Duration = Duration::from_millis(500);

pub fn run(o: &Opts) {
    let (cols, rows) = o.size.unwrap_or_else(host::term_size);
    let scene_rows = rows.saturating_sub(1).max(4);
    let t0 = Instant::now();
    let mut r = Renderer::new(cols, scene_rows);
    let build_ms = t0.elapsed().as_secs_f64() * 1e3;
    let (mut enc, mut drive) = (Encoder::new(o.depth), Drive::new());
    let mut buf = Vec::with_capacity(1 << 20);
    enc.reset(&mut buf);
    let (start, mut last) = (Instant::now(), Instant::now());
    let (mut sampled, mut said) = (start - SAMPLE, start - STATUS);
    let (mut inp, mut bytes) = (Inputs::default(), 0);
    let mut keys = o.keys.then(keys::Keys::open);
    while start.elapsed().as_secs_f32() < o.seconds {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32();
        last = now;
        if sampled.elapsed() >= SAMPLE {
            inp = drive.sample(host::read(start));
            sampled = now;
        }
        if keys.as_mut().is_some_and(|k| k.walk(&mut r, dt)) {
            break;
        }
        let t = Instant::now();
        let before = buf.len();
        enc.frame(r.frame(&inp, dt), cols, 0, &mut buf);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        inp.release = 0;
        if said.elapsed() >= STATUS {
            let what = (cols, scene_rows, depth_name(o.depth));
            let text = status::text(drive.switch_rate, what, build_ms, ms, bytes);
            status::line(&mut buf, o, scene_rows, cols, &text);
            enc.forget_pen();
            said = now;
        }
        bytes = buf.len() - before;
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(&buf).and_then(|_| out.flush());
        buf.clear();
        std::thread::sleep(FRAME.saturating_sub(now.elapsed()));
    }
    println!("\x1b[0m\x1b[{rows};1H\x1b[?25h");
}
