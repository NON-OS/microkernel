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

//! The art screens as the loader draws them, over the art it ships: every
//! stage and refusal, at the display sizes a machine is likely to have.

use crate::tui::canvas::{Canvas, Said};
use crate::tui::model::*;
use crate::tui::nxa::{decode, Art};
use crate::tui::scene::{paint, Cover, Shade};
use crate::tui::screen::{load, menu, setup, Key, Look, Sheet};
use crate::tui::setup::{Cursor, Kind, Row, Source};
use std::sync::OnceLock;

const SIZES: [(i32, i32); 9] = [
    (800, 600),
    (1024, 768),
    (1280, 720),
    (1280, 1024),
    (1366, 768),
    (1920, 1080),
    (2560, 1440),
    (3440, 1440),
    (3840, 2160),
];

fn art(n: usize) -> &'static Art {
    static ART: [OnceLock<Art>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    let file: [&[u8]; 3] = [
        include_bytes!("../../../assets/art/menu.nxa"),
        include_bytes!("../../../assets/art/load.nxa"),
        include_bytes!("../../../assets/art/setup.nxa"),
    ];
    ART[n].get_or_init(|| decode(file[n]).expect("the art decodes"))
}

pub struct Shot {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    pub ground: Vec<u32>,
    pub texts: Vec<Said>,
}

fn shoot(
    s: &Sheet,
    art: Option<&Art>,
    cover: Cover,
    shades: &[Shade],
    draw: impl Fn(&mut Canvas<'_>),
) -> Shot {
    let mut ground = vec![0u32; (s.w * s.h) as usize];
    let art = art.filter(|_| !s.look.contrast);
    paint(&mut ground, (s.w, s.h), 0, art, cover, shades, |u| s.px(u));
    let mut px = ground.clone();
    let texts = {
        let mut c = Canvas::new(s.w as usize, 0, &mut px);
        draw(&mut c);
        c.texts
    };
    Shot { w: s.w, h: s.h, px, ground, texts }
}

fn sheet((w, h): (i32, i32)) -> Sheet {
    Sheet::new(w, h, Look::default()).expect("large enough")
}

const REL: Release<'static> = Release { version: b"0.9.4", channel: b"alpha" };
const NEEDS: [Need<'static>; 2] =
    [Need { name: b"Secure Boot", met: false }, Need { name: b"a TPM", met: false }];

fn entry(label: &'static [u8], about: &'static [u8]) -> Entry<'static> {
    Entry {
        label,
        about,
        spec: b"",
        kind: EntryKind::Boot,
        policy: Some(b"STANDARD"),
        needs: &[],
        danger: false,
    }
}

fn entries() -> Vec<Entry<'static>> {
    vec![
        entry(b"Standard", b"Boots when the kernel is signed, attested and current."),
        Entry {
            needs: &NEEDS,
            ..entry(b"Hardened", b"Standard, and refuses to boot without Secure Boot and a TPM.")
        },
        entry(b"Safe Mode", b"No network, no audio, no optional apps."),
        entry(b"Air-Gapped", b"No network driver or service starts."),
        entry(b"Recovery", b"A terminal and files. No network, no setup."),
        entry(b"Install N\xD8NOS", b"Writes to the disk you choose, after you confirm."),
        Entry {
            kind: EntryKind::Toggle { on: false },
            policy: None,
            danger: true,
            ..entry(
                b"DMA protection",
                b"Devices may read and write all memory. Only with no IOMMU. Enter switches it.",
            )
        },
        Entry { kind: EntryKind::Power, policy: None, ..entry(b"Shut down", b"Power off.") },
    ]
}

const MENU_KEYS: [Key<'static>; 3] =
    [(b"\x18\x19", b"Select"), (b"Enter", b"Start"), (b"K", b"Kernel setup")];

fn menu_shot(size: (i32, i32), sel: usize, look: Look) -> Shot {
    let s = Sheet::new(size.0, size.1, look).unwrap();
    let e = entries();
    let m = Menu {
        release: REL,
        machine: Machine::default(),
        entries: &e,
        sel,
        default: 0,
        remaining_s: 7,
        total_s: 10,
        detail: false,
    };
    shoot(&s, Some(art(0)), menu::cover(&s), &menu::SHADES, |c| menu::draw(c, &s, &m, &MENU_KEYS))
}

const CHECKS: [(&[u8], &[u8], u32); 5] = [
    (b"MEASURE", b"6F1C3A9E52D708B46F1C3A9E52D708B4", 31),
    (b"SIGNATURE", b"3F9A1C07D2E21B553F9A1C07D2E21B55", 12),
    (b"ROLLBACK", b"index 14, floor 14", 2),
    (b"PROOF", b"9E0D44B17AC3F2089E0D44B17AC3F208", 412),
    (b"IMAGE", b"41.2 MB", 9),
];

/// The checks with `passed` of them done, and the next in `state`.
fn checks(passed: usize, state: State) -> Vec<Check<'static>> {
    CHECKS
        .iter()
        .enumerate()
        .map(|(i, &(label, value, ms))| {
            let state = match i {
                i if i < passed => State::Passed,
                i if i == passed => state,
                _ => State::Pending,
            };
            let done = matches!(state, State::Passed | State::Refused);
            Check {
                label,
                value: if done { value } else { b"" },
                state,
                ms: done.then_some(ms),
                at_ms: None,
            }
        })
        .collect()
}

fn verify<'a>(checks: &'a [Check<'a>]) -> Verify<'a> {
    Verify { release: REL, checks, outcome: Outcome::Running, elapsed_ms: None, display: None }
}

fn load_shot(size: (i32, i32), k: &[Check<'_>]) -> Shot {
    let s = sheet(size);
    let v = verify(k);
    shoot(&s, Some(art(1)), load::cover(&s), &load::shades(&s), |c| {
        load::draw(c, &s, &v, true, &[], b"N\xD8NOS 0.9.4")
    })
}

/// The kernel taking over with `left_out` of the checks not made.
fn over_shot(size: (i32, i32), left_out: usize) -> Shot {
    let mut k = checks(CHECKS.len(), State::Pending);
    for c in k.iter_mut().skip(2).take(left_out) {
        (c.state, c.value) = (State::Unchecked, b"");
    }
    let (s, v) = (sheet(size), Verify { outcome: Outcome::Verified, ..verify(&k) });
    shoot(&s, Some(art(1)), load::cover(&s), &load::shades(&s), |c| {
        load::draw(c, &s, &v, true, &[], b"Starting the kernel")
    })
}

fn refused_shot(size: (i32, i32), k: Option<&[Check<'_>]>, words: [&[u8]; 4]) -> Shot {
    refused_on(Some(art(1)), size, k, words)
}

fn refused_on(
    art: Option<&Art>,
    size: (i32, i32),
    k: Option<&[Check<'_>]>,
    words: [&[u8]; 4],
) -> Shot {
    let s = sheet(size);
    let [title, what, remedy, reason] = words;
    let checks = k.map(verify);
    let r = Refusal { title, what, remedy, reason, checks, restart_in_s: Some(23) };
    shoot(&s, art, load::cover(&s), &load::shades(&s), |c| {
        load::refused(c, &s, &r, &[(b"Any key", b"Restart now")])
    })
}

/// Kernel setup, with this in place of what was proven.
struct Sample(bool);

const SECTIONS: [&[u8]; 8] = [
    b"Security",
    b"Privacy",
    b"Network",
    b"Hardware",
    b"Display",
    b"Boot",
    b"Diagnostics",
    b"Proofs",
];

const ROWS: [Row<'static>; 5] = [
    Row {
        name: b"Security policy",
        value: b"Standard",
        help: b"N\xD8NOS starts when the kernel is signed, attested and current.",
        lock: None,
        kind: Kind::Option,
        changed: false,
    },
    Row {
        name: b"DMA protection",
        value: b"On",
        help: b"",
        lock: Some(b"This machine has an IOMMU"),
        kind: Kind::Option,
        changed: false,
    },
    Row {
        name: b"Kernel self-attestation",
        value: b"On",
        help: b"",
        lock: Some(b"Fixed by the seal"),
        kind: Kind::Option,
        changed: false,
    },
    Row {
        name: b"Rollback floor",
        value: b"9",
        help: b"",
        lock: Some(b"Raised only by a release"),
        kind: Kind::Option,
        changed: false,
    },
    Row {
        name: b"Release keys",
        value: b"Ed25519, ML-DSA-65",
        help: b"",
        lock: Some(b"Built into the loader"),
        kind: Kind::Option,
        changed: false,
    },
];

/// The section that is only read.
const PROOFS: [Row<'static>; 4] = [
    Row {
        name: b"Kernel signature",
        value: b"Valid",
        help: b"",
        lock: Some(b"Checked on this boot"),
        kind: Kind::Checked(true),
        changed: false,
    },
    Row {
        name: b"Kernel proof",
        value: b"Valid",
        help: b"",
        lock: Some(b"Checked on this boot"),
        kind: Kind::Checked(true),
        changed: false,
    },
    Row {
        name: b"Proven under root",
        value: b"8743fbf5c005d25b",
        help: b"",
        lock: Some(b"Checked on this boot"),
        kind: Kind::Checked(true),
        changed: false,
    },
    Row {
        name: b"Saved settings",
        value: b"Sealed to this machine",
        help: b"",
        lock: Some(b"Read on this boot"),
        kind: Kind::Read,
        changed: false,
    },
];

const READ: usize = SECTIONS.len() - 1;

impl Source for Sample {
    fn sections(&self) -> usize {
        SECTIONS.len()
    }
    fn section(&self, s: usize) -> &[u8] {
        SECTIONS[s]
    }
    fn rows(&self, s: usize) -> usize {
        if s == READ {
            PROOFS.len()
        } else {
            ROWS.len()
        }
    }
    /// The last section holds only what is read, and never changes.
    fn row(&self, s: usize, r: usize) -> Row<'_> {
        let row = if s == READ { PROOFS[r] } else { ROWS[r] };
        match row.kind {
            Kind::Checked(_) => Row { kind: Kind::Checked(self.0), ..row },
            _ => row,
        }
    }
    fn step(&mut self, _: usize, _: usize, _: bool) -> bool {
        false
    }
}

const SETUP_KEYS: [Key<'static>; 5] = [
    (b"\x18\x19", b"Option"),
    (b"\x11\x10", b"Change"),
    (b"Tab", b"Section"),
    (b"U", b"Undo"),
    (b"F10", b"Save and start"),
];

fn setup_shot(
    size: (i32, i32),
    (section, row): (usize, usize),
    ask: Option<setup::Ask<'_>>,
) -> Shot {
    setup_of(&Sample(true), size, (section, row), ask)
}

fn setup_of(
    src: &Sample,
    size: (i32, i32),
    (section, row): (usize, usize),
    ask: Option<setup::Ask<'_>>,
) -> Shot {
    let s = sheet(size);
    let v = setup::View {
        at: Cursor { section, row },
        ask,
        keys: &SETUP_KEYS,
        note: b"Saves stay on this machine",
        seconds: b"",
    };
    shoot(&s, Some(art(2)), setup::cover(&s), &setup::SHADES, |c| setup::draw(c, &s, src, &v))
}

/// Every shot by name, at one size.
fn all(size: (i32, i32)) -> Vec<(String, Shot)> {
    let words: [&[u8]; 4] = [
        b"The kernel proof was refused",
        b"The proof does not match an enrolled root.",
        b"Use the loader and kernel of one release together, and write the boot media again.",
        b"attestation: root not enrolled",
    ];
    let mut out = vec![
        ("menu-0".into(), menu_shot(size, 0, Look::default())),
        ("menu-1".into(), menu_shot(size, 1, Look::default())),
        ("menu-6".into(), menu_shot(size, 6, Look::default())),
        ("load-0".into(), load_shot(size, &checks(0, State::Running))),
        ("load-3".into(), load_shot(size, &checks(3, State::Running))),
        ("load-5".into(), load_shot(size, &checks(5, State::Pending))),
        ("load-over".into(), over_shot(size, 2)),
        ("refused-3".into(), refused_shot(size, Some(&checks(3, State::Refused)), words)),
        ("refused".into(), refused_shot(size, None, words)),
        ("setup-0".into(), setup_shot(size, (0, 0), None)),
        ("setup-4".into(), setup_shot(size, (0, 4), None)),
        ("setup-read".into(), setup_shot(size, (READ, 0), None)),
    ];
    let ask = setup::Ask {
        title: b"Start with these changes?",
        text: b"They are saved on this machine and measured before the kernel starts.",
        changes: &[(b"Camera", b"Off", b"On"), (b"Network", b"On", b"Off")],
    };
    out.push(("setup-ask".into(), setup_shot(size, (0, 0), Some(ask))));
    out
}

/// With NONOS_SCREENS set to a folder, every shot as a PPM picture in it.
#[test]
fn shots_to_look_at() {
    let Ok(dir) = std::env::var("NONOS_SCREENS") else { return };
    for size in SIZES {
        for (name, shot) in all(size) {
            let mut b = format!("P6 {} {} 255\n", shot.w, shot.h).into_bytes();
            b.extend(shot.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
            std::fs::write(format!("{dir}/{}x{}-{name}.ppm", size.0, size.1), b).unwrap();
        }
    }
    for percent in [10, 25, 50, 80, 99] {
        let shot = held_at(percent);
        let mut b = format!("P6 {} {} 255\n", shot.w, shot.h).into_bytes();
        b.extend(shot.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
        std::fs::write(format!("{dir}/held-{percent}.ppm"), b).unwrap();
    }
}

/// The mark with `percent` of a hundred checks passed.
fn held_at(percent: usize) -> Shot {
    let one = |state| Check { label: b"", value: b"", state, ms: None, at_ms: None };
    let k: Vec<_> =
        (0..100).map(|i| one(if i < percent { State::Passed } else { State::Pending })).collect();
    let (s, v) = (sheet((1920, 1080)), verify(&k));
    shoot(&s, Some(art(1)), load::cover(&s), &load::shades(&s), |c| {
        load::draw(c, &s, &v, false, &[], b"")
    })
}

#[test]
fn the_slash_on_the_display_has_no_notch_at_the_centre() {
    let s = sheet((1920, 1080));
    let (foot, head, half) = load::slash(&s);
    for percent in [10, 25, 50, 80, 99] {
        let shot = held_at(percent);
        for step in 0..100 {
            let t = (step as f32 + 0.5) / 100.0;
            /* The pixel where the light ends is part lit. */
            if (t - percent as f32 / 100.0).abs() < 0.02 {
                continue;
            }
            for across in [-0.6 * half, 0.0, 0.6 * half] {
                let x = foot.0 + (head.0 - foot.0) * t + across;
                let y = foot.1 + (head.1 - foot.1) * t + across * 0.9;
                let lit = shot.px[y as usize * shot.w as usize + x as usize] & 0xFF_FFFF
                    == CYAN & 0xFF_FFFF;
                assert_eq!(lit, t < percent as f32 / 100.0, "{percent} %: {step} along, {across}");
            }
        }
    }
}

fn fnv(px: &[u32]) -> u64 {
    px.iter().fold(0xCBF2_9CE4_8422_2325, |h, p| (h ^ *p as u64).wrapping_mul(0x100_0000_01B3))
}

/// The pixels of every shot at the three sizes that matter most, as
/// checksums; look at the pictures (shots_to_look_at) before taking new ones
/// with NONOS_SCREENS_BLESS set.
#[test]
fn every_shot_is_the_golden_one() {
    let mut now = String::new();
    for size in [(800, 600), (1920, 1080), (3840, 2160)] {
        for (name, shot) in all(size) {
            now += &format!("{}x{} {name} {:016x}\n", size.0, size.1, fnv(&shot.px));
        }
    }
    if std::env::var_os("NONOS_SCREENS_BLESS").is_some() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/src/tui_tests/golden/screens.txt");
        std::fs::write(file, &now).unwrap();
        return;
    }
    let golden = include_str!("golden/screens.txt");
    let moved: Vec<_> = now.lines().zip(golden.lines()).filter(|(a, b)| a != b).collect();
    assert!(moved.is_empty() && now.len() == golden.len(), "{moved:?}");
}

#[test]
fn a_frame_drawn_in_bands_is_the_frame_drawn_whole() {
    let s = sheet((1366, 768));
    let k = checks(3, State::Refused);
    let words: [&[u8]; 4] = [b"The kernel proof was refused", b"What", b"Remedy", b"reason"];
    let whole = refused_shot((s.w, s.h), Some(&k), words);
    let [title, what, remedy, reason] = words;
    let r =
        Refusal { title, what, remedy, reason, checks: Some(verify(&k)), restart_in_s: Some(23) };
    for band in [1usize, 7, 64] {
        let mut px = vec![0u32; whole.px.len()];
        for (i, rows) in px.chunks_mut(s.w as usize * band).enumerate() {
            let y0 = i * band;
            let (cover, shades) = (load::cover(&s), load::shades(&s));
            paint(rows, (s.w, s.h), y0 as i32, Some(art(1)), cover, &shades, |u| s.px(u));
            let mut c = Canvas::new(s.w as usize, y0, rows);
            load::refused(&mut c, &s, &r, &[(b"Any key", b"Restart now")]);
        }
        let first = px.iter().zip(&whole.px).position(|(a, b)| a != b);
        assert_eq!(first.map(|i| (i % s.w as usize, i / s.w as usize)), None, "band {band}");
    }
}

/// Every refusal the loader can put in words, with its reason.
fn refusals() -> Vec<[&'static [u8]; 4]> {
    use crate::refusal::{advice::advice, kernel::KERNEL, platform::PLATFORM, policy::POLICY};
    let known =
        KERNEL.iter().chain(PLATFORM.iter()).chain(POLICY.iter()).map(|(reason, _)| *reason);
    known
        .chain([&b"something no table names"[..]])
        .flat_map(|reason| {
            [false, true].map(|raised| {
                let a = advice(reason, raised);
                [a.title, a.what, a.remedy, reason]
            })
        })
        .collect()
}

fn overlap(a: &Said, b: &Said) -> bool {
    let (p, q) = (a.at, b.at);
    /* The boxes hold ascent and descent; the letters of two lines closer
     * than that still stand clear of each other by a quarter of the size. */
    let slack = a.px.max(b.px) / 4;
    p.0 < q.2 && q.0 < p.2 && p.1 + slack < q.3 && q.1 + slack < p.3
}

fn clear(name: &str, size: (i32, i32), shot: &Shot) {
    let said: Vec<_> = shot.texts.iter().filter(|t| t.at.2 > t.at.0).collect();
    for (i, t) in said.iter().enumerate() {
        let words = String::from_utf8_lossy(&t.text);
        let (l, top, r, foot) = t.at;
        let inside = l >= 0 && top >= 0 && r <= shot.w && foot <= shot.h;
        assert!(inside, "{size:?} {name}: {words:?} leaves the display at {:?}", t.at);
        assert!(t.px >= 12, "{size:?} {name}: {words:?} is {} px", t.px);
        for u in &said[i + 1..] {
            let other = String::from_utf8_lossy(&u.text);
            assert!(
                !overlap(t, u),
                "{size:?} {name}: {words:?} {:?} and {other:?} {:?}",
                t.at,
                u.at
            );
        }
    }
}

#[test]
fn no_text_leaves_the_display_or_lies_on_another() {
    for size in SIZES {
        for (name, shot) in all(size) {
            clear(&name, size, &shot);
        }
        for sel in 0..entries().len() {
            let look = Look { large: true, contrast: true };
            clear("menu", size, &menu_shot(size, sel, Look::default()));
            clear("large menu", size, &menu_shot(size, sel, look));
        }
    }
}

#[test]
fn every_refusal_fits_every_display() {
    for size in SIZES {
        for words in refusals() {
            clear("refused", size, &refused_on(None, size, None, words));
            for i in 0..CHECKS.len() {
                let k = checks(i, State::Refused);
                clear("refused", size, &refused_on(None, size, Some(&k), words));
            }
        }
    }
}

#[test]
fn every_character_of_every_refusal_is_in_the_type() {
    use crate::tui::face::{Face, Type};
    for face in [Face::Text, Face::Strong, Face::Mono] {
        let t = Type { face, size64: 64 * 20, track: 0 };
        for words in refusals() {
            for &c in words.concat().iter() {
                assert!(t.width(&[c]) > 0, "{face:?} lacks {c:#x}");
            }
        }
    }
}

/// Relative luminance, as WCAG 2 defines it.
fn luminance(p: u32) -> f64 {
    let ch = |shift: u32| {
        let v = (p >> shift & 0xFF) as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
}

/// The contrast of `t` with what lies under it: over the whole box, and over
/// the brightest twentieth of it.
fn contrast(shot: &Shot, t: &Said) -> (f64, f64) {
    let mut under = Vec::new();
    for y in t.at.1.max(0)..t.at.3.min(shot.h) {
        for x in t.at.0.max(0)..t.at.2.min(shot.w) {
            let g = shot.ground[(y * shot.w + x) as usize];
            let ink = crate::tui::canvas::blend(g, t.paint.rgb, t.paint.a);
            under.push((luminance(ink) + 0.05) / (luminance(g) + 0.05));
        }
    }
    under.sort_by(f64::total_cmp);
    (under[under.len() / 2], under[under.len() / 20])
}

#[test]
fn text_stands_out_from_the_art_at_every_size() {
    let mut weak = Vec::new();
    for size in SIZES {
        for (name, shot) in all(size) {
            for t in shot.texts.iter().filter(|t| t.at.2 > t.at.0) {
                /* Ink on the solid bar is dark on light, checked below. */
                if t.paint.rgb == 0xFF05_0608 {
                    continue;
                }
                let (mid, worst) = contrast(&shot, t);
                let words = String::from_utf8_lossy(&t.text);
                if mid < 4.5 || worst < 3.0 {
                    weak.push(format!("{size:?} {name}: {words:?} {mid:.1} {worst:.1}"));
                }
            }
        }
    }
    assert!(weak.is_empty(), "{weak:#?}");
    let bar = luminance(0xFF66_FFFF) + 0.05;
    let ink = luminance(crate::tui::canvas::blend(0xFF66_FFFF, 0xFF05_0608, 204)) + 0.05;
    assert!(bar / ink >= 4.5);
}

/// Pixels of exactly `rgb` in the picture.
fn count(shot: &Shot, rgb: u32) -> usize {
    shot.px.iter().filter(|&&p| p == rgb).count()
}

const CYAN: u32 = 0xFF66_FFFF;
const AMBER: u32 = 0xFFFF_B547;

#[test]
fn nothing_is_lit_before_its_check_has_passed() {
    let size = (1920, 1080);
    let mut before = 0;
    for passed in 0..=CHECKS.len() {
        let lit = count(&load_shot(size, &checks(passed, State::Pending)), CYAN);
        for state in [State::Running, State::Unchecked, State::Refused] {
            if passed < CHECKS.len() {
                let shot = load_shot(size, &checks(passed, state));
                assert_eq!(count(&shot, CYAN), lit, "{passed} passed, the next {state:?}");
            }
        }
        if passed == 0 {
            assert_eq!(lit, 0, "nothing has passed, nothing is lit");
        } else {
            assert!(lit > before + 14 * 14, "{passed} passed: {lit} after {before}");
        }
        before = lit;
    }
    assert!(before > 30_000, "the whole mark is lit once every check has passed");
}

/// The mark lights for what passed, and is whole as the kernel takes over.
/// What was left out is told by the dashes and in amber at the foot.
#[test]
fn the_mark_is_whole_as_the_kernel_takes_over() {
    let (all, some) = (over_shot((1920, 1080), 0), over_shot((1920, 1080), 2));
    assert_eq!(count(&all, CYAN), count(&some, CYAN) + 2 * 14 * 14, "all but two squares");
    let said = |shot: &Shot, what: &[u8]| {
        let t = shot.texts.iter().find(|t| t.text == what).expect("its line");
        t.paint.rgb
    };
    assert_eq!(said(&some, b"Starting the kernel, 2 not checked"), AMBER);
    assert_ne!(said(&all, b"Starting the kernel"), AMBER);
}

#[test]
fn a_refusal_lights_amber_only_as_far_as_the_checks_got() {
    let words = refusals()[0];
    let mut before = 0;
    for i in 0..CHECKS.len() {
        let shot = refused_shot((1920, 1080), Some(&checks(i, State::Refused)), words);
        assert_eq!(count(&shot, CYAN), i * 14 * 14, "only the squares of what passed are cyan");
        let amber = count(&shot, AMBER);
        assert!(amber > before, "{i}");
        before = amber;
    }
}

#[test]
fn the_light_is_the_part_of_the_circle_asked_for() {
    for share in [0.0f32, 0.1, 0.2, 0.25, 0.4, 0.5, 0.6, 0.75, 0.8, 0.9, 1.0] {
        let mut sum = 0.0f64;
        let mut n = 0.0f64;
        for y in 0..400 {
            for x in 0..400 {
                let (dx, dy) = (x as f64 + 0.5 - 200.0, y as f64 + 0.5 - 200.0);
                if dx * dx + dy * dy < 190.0 * 190.0 {
                    n += 1.0;
                    sum +=
                        load::lit((x as f32 + 0.5, y as f32 + 0.5), (200.0, 200.0), share) as f64;
                }
            }
        }
        assert!((sum / n - share as f64).abs() < 0.004, "{share}: {}", sum / n);
    }
}

/// Every share a boot can show, and those a person would look at.
#[test]
fn no_edge_of_the_light_crosses_the_slash_at_any_share() {
    let s = sheet((1920, 1080));
    let (centre, slash) = (load::cover(&s).at(958.0, 485.0), load::slash(&s));
    let (foot, head, half) = slash;
    let long = ((head.0 - foot.0).powi(2) + (head.1 - foot.1).powi(2)).sqrt();
    let (ux, uy) = ((head.0 - foot.0) / long, (head.1 - foot.1) / long);
    for percent in [0, 10, 20, 25, 40, 50, 60, 75, 80, 90, 99, 100] {
        let share = percent as f32 / 100.0;
        let mut whole = 0;
        for along in 0..long as i32 {
            let at = |across: f32| {
                let t = along as f32;
                let p = (foot.0 + ux * t - uy * across, foot.1 + uy * t + ux * across);
                load::glow(p, centre, slash, share)
            };
            let middle = at(0.0);
            for across in -(half as i32)..=half as i32 {
                let v = at(across as f32);
                assert!((v - middle).abs() < 0.01, "{percent} %: {along} along, {across} across");
            }
            whole += (middle > 0.5) as i32;
        }
        let want = share * long;
        assert!((whole as f32 - want).abs() <= 1.5, "{percent} %: {whole} of {want} lit");
        /* The ring turns as before: a point clear of the slash. */
        for (x, y) in [(958.0, 355.0), (1070.0, 485.0), (958.0, 614.0), (845.0, 485.0)] {
            let p = load::cover(&s).at(x, y);
            assert_eq!(load::glow(p, centre, slash, share), load::lit(p, centre, share));
        }
    }
}

#[test]
fn the_ledger_never_lies_on_the_mark() {
    let k = checks(CHECKS.len(), State::Pending);
    for size in SIZES {
        for large in [false, true] {
            let s = Sheet::new(size.0, size.1, Look { large, contrast: true }).unwrap();
            let shot = shoot(&s, None, load::cover(&s), &[], |c| {
                load::draw(c, &s, &verify(&k), true, &[], b"")
            });
            clear("large ledger", size, &shot);
            let foot = load::cover(&s).at(0.0, load::MARK_FOOT).1 as i32;
            let first = shot.texts.iter().find(|t| t.text == b"Measure").unwrap();
            assert!(first.at.1 >= foot, "{size:?} large {large}: {} on {foot}", first.at.1);
        }
    }
}

#[test]
fn a_section_with_nothing_to_choose_marks_no_row() {
    let plain = setup_shot((1920, 1080), (READ, 0), None);
    let bar = |s: &Shot| s.texts.iter().filter(|t| t.paint.rgb == 0xFF05_0608).count();
    assert_eq!(bar(&plain), 0, "a row looks as if it could be changed");
    assert!(bar(&setup_shot((1920, 1080), (0, 1), None)) > 0, "the cursor is lost");
    assert!(!Cursor { section: READ, row: 0 }.can_change(&Sample(true)));
    assert!(Cursor { section: 0, row: 1 }.can_change(&Sample(true)));
}

/// The line at the foot goes when there is no room, so what a save comes to
/// has to fit beside every key.
#[test]
fn what_a_save_comes_to_is_never_left_out() {
    use crate::setup::saved::Keeping;
    let at = Cursor { section: 0, row: 0 };
    for size in SIZES {
        let s = sheet(size);
        for keeping in [Keeping::Sealed, Keeping::Unsealed, Keeping::ThisStart] {
            let note = keeping.note();
            let v = setup::View { at, ask: None, keys: &SETUP_KEYS, note, seconds: b"" };
            let shot =
                shoot(&s, None, setup::cover(&s), &[], |c| setup::draw(c, &s, &Sample(true), &v));
            assert!(shot.texts.iter().any(|t| t.text == note), "{size:?} {keeping:?}");
        }
    }
}

/// What was proven stands in whole white with the mark of the checks, and
/// what did not hold never carries it.
#[test]
fn a_proof_is_white_and_marked_as_on_the_checks() {
    let [held, not] = [true, false].map(|p| setup_of(&Sample(p), (1920, 1080), (READ, 0), None));
    let paint = |s: &Shot, name: &[u8]| s.texts.iter().find(|t| t.text == name).unwrap().paint;
    for r in PROOFS {
        assert_eq!((paint(&held, r.name).a, paint(&held, r.value).a), (255, 255), "{:?}", r.name);
    }
    let options = setup_shot((1920, 1080), (0, 0), None);
    assert!(paint(&options, b"Release keys").a < 255, "an option out of reach is dimmed");
    let count = |s: &Shot, rgb: u32| s.px.iter().filter(|p| **p == rgb).count();
    assert_eq!(count(&held, CYAN) - count(&not, CYAN), 3 * 14 * 14);
    assert_eq!((count(&held, AMBER), count(&not, AMBER)), (0, 3 * 14 * 2));
}

#[test]
fn a_display_with_no_art_shows_plain_ground_and_every_word() {
    let s = sheet((1024, 768));
    let k = checks(2, State::Running);
    let v = verify(&k);
    let plain = shoot(&s, None, load::cover(&s), &load::shades(&s), |c| {
        load::draw(c, &s, &v, true, &[], b"N\xD8NOS 0.9.4")
    });
    assert!(plain.ground.iter().all(|&p| p == crate::tui::scene::SHADE));
    assert_eq!(plain.texts, load_shot((1024, 768), &k).texts);
}

#[test]
fn a_display_too_small_has_no_sheet() {
    assert!(Sheet::new(799, 600, Look::default()).is_none());
    assert!(Sheet::new(800, 599, Look::default()).is_none());
    assert!(Sheet::new(800, 600, Look::default()).is_some());
}

/// The brightest pixel of the art under the ledger: from its first line to the
/// foot of its last, across its whole width.
fn under_the_ledger(shot: &Shot, right: impl Fn(i32) -> i32) -> u32 {
    let label = |t: &&Said| CHECKS.iter().any(|k| k.0.eq_ignore_ascii_case(&t.text));
    let of = |f: fn(&Said) -> i32| shot.texts.iter().filter(label).map(f);
    let (left, top) = (of(|t| t.at.0).min().unwrap(), of(|t| t.at.1).min().unwrap());
    let foot = of(|t| t.at.3).max().unwrap();
    let grey = |p: u32| ((p >> 16 & 255) * 299 + (p >> 8 & 255) * 587 + (p & 255) * 114) / 1000;
    let all = (top..foot).flat_map(|y| (left..right(left)).map(move |x| (y * shot.w + x) as usize));
    all.map(|i| grey(shot.ground[i])).max().unwrap()
}

#[test]
fn no_line_of_the_ledger_meets_the_sill() {
    for size in SIZES {
        let right = |left: i32| left + sheet(size).px(540);
        for (name, shot) in all(size) {
            if name == "load-5" || name == "load-over" {
                /* The seams of the slab reach 35 and its edge, which only the
                 * ledger of an 800 pixel display is wide enough to reach, 55;
                 * the sill starts at 44 and its light and the posts pass 140. */
                let most = if size.0 == 800 { 60 } else { 40 };
                let grey = under_the_ledger(&shot, right);
                assert!(grey < most, "{size:?} {name}: a pixel of {grey} under a line");
            }
        }
    }
}
