// NONOS Operating System (AGPL-3.0-or-later)
//! The System theme lets the desktop show through in every scheme but high
//! contrast, and whatever stands behind the window, black or white, its text
//! still reads on the body and on both command block grounds.

use nonos_toolkit::theme::contrast::{at_least, BODY, LARGE};
use nonos_toolkit::theme::derive::{mix, opaque};

use nonos_toolkit::theme::{roles, store, theme_of, SCHEMES};

use crate::paint::chrome_ground::chrome_ground;
use crate::paint::shade::text_grounds;
use crate::strip_boxes::serial;
use crate::term::theme::system;
use crate::term::theme::types::Theme;

/// What each of the grounds of `bg` looks like over black and over white.
fn seen(bg: u32) -> Vec<u32> {
    let over = |g: u32| [0xFF00_0000, 0xFFFF_FFFF].map(|b| mix(b, opaque(g), (g >> 24) as u8));
    text_grounds(bg).into_iter().flat_map(over).collect()
}

fn reads(name: &str, ink: u32, bg: u32, floor: u32) {
    for g in seen(bg) {
        assert!(at_least(ink, g, floor), "{name}: {ink:#010x} on {g:#010x}");
    }
}

fn each(mut see: impl FnMut(&str, Theme, [u32; 16])) {
    let _alone = serial();
    for i in 0..SCHEMES.len() as u8 {
        store::replace(theme_of(i, false));
        see(&format!("scheme {i}"), system::theme(&roles()), system::ansi(&roles()));
    }
    store::replace(theme_of(0, true));
    see("high contrast", system::theme(&roles()), system::ansi(&roles()));
    store::replace(theme_of(0, false));
}

#[test]
fn the_desktop_shows_through_in_every_scheme_but_high_contrast() {
    each(|name, t, _| {
        let alpha = t.bg >> 24;
        if name == "high contrast" {
            assert_eq!(alpha, 0xFF, "{name}");
        } else {
            assert!((184..0xFF).contains(&alpha), "{name}: alpha {alpha}");
        }
    });
}

#[test]
fn text_reads_over_black_and_over_white() {
    each(|name, t, ansi| {
        for (what, ink) in [("fg", t.fg), ("accent", t.accent), ("path", t.path)] {
            reads(&format!("{name} {what}"), ink, t.bg, BODY);
        }
        for (what, ink) in [("ok", t.ok), ("err", t.err)] {
            reads(&format!("{name} {what}"), ink, t.bg, BODY);
        }
        reads(&format!("{name} dim"), t.dim, t.bg, LARGE);
        for i in (1..=7).chain(9..=14) {
            reads(&format!("{name} colour {i}"), ansi[i], t.bg, BODY);
        }
        assert!(ansi.iter().all(|c| c >> 24 == 0xFF), "{name}: a program colour is see-through");
    });
}

#[test]
fn the_chrome_is_as_see_through_as_the_body() {
    assert_eq!(chrome_ground(0xB800_0308, 0xFF11_2233), 0xB811_2233);
    assert_eq!(chrome_ground(0xFF07_090B, 0xFF11_2233), 0xFF11_2233);
}
