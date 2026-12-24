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
//! Any bytes as a multitouch device and the reports it sends, through the
//! layout, frame assembler and first-finger pick of the touchpad drivers as
//! they ship (`hid/report_desc/multitouch/`). The device is a digitizer of
//! one to ten fingers, a pad or a screen, or any bytes as its descriptor. A
//! frame that names its Contact Count holds exactly that many fingers, up to
//! the ten slots, and one that names none at most the slots; on a digitizer
//! whose fingers share one range no finger lies outside it; a screen posts
//! presses and moves inside the router's absolute range, a press only with
//! nothing held, a move or release only while held; a held finger unheard
//! for SILENT_MS of serving passes is let go, never sooner; and the first
//! finger is down exactly when one is, with no more contacts than the frame
//! holds. A pad's frames then drive the gesture engine as the driver feeds it: no
//! report moves the cursor past the motion cap, and every press it posts is
//! released once, with no click of one finger or two inside it.

#![no_main]

use i2c_hid_proofs::hid::{primary, Multitouch, ScreenEvent, Surface, TouchSample};
use i2c_hid_proofs::input::TouchGesture;
use libfuzzer_sys::fuzz_target;

/// The router's absolute range a screen is scaled to (ABS_MAX in screen.rs).
const ABS_MAX: u32 = 0x7FFF;

/// The silence a held finger is let go after (SILENT_MS in screen.rs).
const SILENT_MS: u64 = 300;

/// Finger collections of tip, confidence, six pad bits, an 8-bit id and
/// 16-bit X to 4000 and Y to 3000, then Contact Count and one button, in
/// report 4 under an Application collection of `kind` (HID 1.11 items).
fn digitizer(kind: u8, fingers: usize) -> Vec<u8> {
    let mut d = vec![0x05, 0x0D, 0x09, kind, 0xA1, 0x01, 0x85, 4];
    for _ in 0..fingers {
        d.extend([0x05, 0x0D, 0x09, 0x22, 0xA1, 0x02, 0x09, 0x42, 0x09, 0x47, 0x25, 0x01]);
        d.extend([0x75, 0x01, 0x95, 0x02, 0x81, 0x02, 0x95, 0x06, 0x81, 0x03, 0x09, 0x51]);
        d.extend([0x25, 0x7F, 0x75, 0x08, 0x95, 0x01, 0x81, 0x02, 0x05, 0x01, 0x26, 0xA0]);
        d.extend([0x0F, 0x75, 0x10, 0x09, 0x30, 0x81, 0x02, 0x26, 0xB8, 0x0B, 0x09, 0x31]);
        d.extend([0x81, 0x02, 0xC0]);
    }
    d.extend([0x05, 0x0D, 0x09, 0x54, 0x25, 0x7F, 0x75, 0x08, 0x95, 0x01, 0x81, 0x02]);
    d.extend([0x05, 0x09, 0x09, 0x01, 0x25, 0x01, 0x75, 0x01, 0x81, 0x02, 0x95, 0x07]);
    d.extend([0x81, 0x03, 0xC0]);
    d
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, mut rest)) = data.split_first() else { return };
    let built = mode & 0x80 == 0;
    let mut mt = if built {
        let kind = if mode & 0x10 != 0 { 0x04 } else { 0x05 };
        Multitouch::new(&digitizer(kind, 1 + usize::from(mode & 0x0F) % 10))
    } else {
        let n = usize::from(mode & 0x7F).min(rest.len());
        let (desc, tail) = rest.split_at(n * 4 % (rest.len() + 1));
        rest = tail;
        Multitouch::new(desc)
    };
    let max = mt.max();
    let (mx, my) = (max.0 as u32, max.1 as u32);
    let mut held = false;
    let (mut gesture, mut pressed) = (TouchGesture::default(), false);
    // The serving pass ticks the screen before it reads: a length byte of
    // F0h or more is a pass with no report, 32 to 512 ms on.
    let (mut now, mut quiet_from, mut fresh) = (0u64, 0u64, false);
    while let Some((&len, tail)) = rest.split_first() {
        rest = tail;
        if len >= 0xF0 {
            now += (u64::from(len & 0x0F) + 1) * 32;
        }
        if core::mem::take(&mut fresh) {
            quiet_from = now;
        }
        if let Some(e) = mt.screen.tick(now) {
            assert!(held && e == ScreenEvent::Release, "{e:?} on a tick, held {held}");
            assert!(now - quiet_from >= SILENT_MS, "let go {} ms unheard", now - quiet_from);
            held = false;
        }
        assert!(!(held && now - quiet_from >= SILENT_MS), "a finger unheard is held");
        if len >= 0xF0 {
            continue;
        }
        let (report, tail) = rest.split_at(usize::from(len).min(rest.len()));
        rest = tail;
        let Some(f) = mt.frame(report) else { continue };
        match f.count {
            Some(c) => assert_eq!(f.n, (c as usize).min(10), "a frame of {c} holds {}", f.n),
            None => assert!(f.n <= 10),
        }
        let fingers = &f.touches[..f.n];
        if built {
            assert!(fingers.iter().all(|t| t.x <= mx && t.y <= my), "a finger past {max:?}");
        }
        let s = primary(&f, max);
        assert_eq!(s.tip, fingers.iter().any(|t| t.tip));
        assert!(s.contacts as usize <= f.n);
        if mt.surface == Surface::Pad {
            pressed = pad(&mut gesture, &s, pressed);
        }
        if mt.surface == Surface::Screen {
            fresh = true;
            for e in mt.screen.step(&f, max).into_iter().flatten() {
                held = match (held, e) {
                    (false, ScreenEvent::Press(x, y)) | (true, ScreenEvent::Move(x, y)) => {
                        assert!(x <= ABS_MAX && y <= ABS_MAX, "a screen event at {x},{y}");
                        true
                    }
                    (true, ScreenEvent::Release) => false,
                    (h, e) => panic!("{e:?} with the pointer held {h}"),
                };
            }
        }
    }
});

/// One sample through the gesture engine; whether a press is held after it.
fn pad(g: &mut TouchGesture, s: &TouchSample, held: bool) -> bool {
    let a = g.on_touch(s);
    if let Some((dx, dy)) = a.motion {
        assert!(dx.abs() <= 36 && dy.abs() <= 36, "a jump of {dx},{dy}");
    }
    let pressing = held || a.button_down || a.button_up;
    assert!(!(a.secondary && pressing), "a secondary click under a press");
    let (down, up) = (a.button_down, a.button_up);
    assert!(!(down && held), "a press or a click inside a press");
    assert!(!(up && !down && !held), "a release with nothing pressed");
    (held || down) && !up
}
