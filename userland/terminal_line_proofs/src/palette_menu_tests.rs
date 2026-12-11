// NONOS Operating System (AGPL-3.0-or-later)
//! The command palette drawn as the shared menu: at 1x and 2x, over a wide
//! and a narrow body, every pixel a hovered or held row lights lies where a
//! click on that row lands.

use nonos_app_skeleton::InputKind::{ButtonDown, PointerAbs};
use nonos_toolkit::design::scale::set_scale;

use crate::palette_boxes::{cases, changed, entries, ev, mid, paint, typed};
use crate::palette_ptr::feed;
use crate::palette_view::{items, matches, view};
use crate::strip_boxes::serial;

#[test]
fn every_lit_pixel_is_where_the_click_lands() {
    let _g = serial();
    let all = entries();
    for (q, body, needle) in cases() {
        set_scale(q);
        let m = matches(&all, needle.as_bytes());
        let rows = items(&m);
        let v = view(body, &rows);
        for i in 0..v.rows {
            let mut pal = typed(needle);
            pal.sel = (i + 1) % v.rows;
            let other = paint(body, &pal, &all);
            feed(&mut pal, &v, &ev(PointerAbs, mid(&v, i)));
            assert_eq!(pal.sel, i, "hovering row {i} of {needle:?} selects it");
            let hovered = paint(body, &pal, &all);
            let lit = changed(&v, &other, &hovered);
            let j = (i + 1) % v.rows;
            assert!(
                v.rows == 1 || lit.contains(&Some(i)),
                "row {i} of {needle:?} lights nothing at {q}"
            );
            assert!(
                lit.iter().all(|&r| r == Some(i) || r == Some(j)),
                "{needle:?} {i} at {q}: {lit:?}"
            );
            feed(&mut pal, &v, &ev(ButtonDown, mid(&v, i)));
            let held = changed(&v, &hovered, &paint(body, &pal, &all));
            assert!(
                !held.is_empty() && held.iter().all(|&r| r == Some(i)),
                "{needle:?} {i} at {q}"
            );
        }
    }
    set_scale(4);
}

#[test]
fn palette_leaves_pixels_outside_its_controls_untouched() {
    let _g = serial();
    let all = entries();
    for (q, body, needle) in cases() {
        set_scale(q);
        let rows = items(&matches(&all, needle.as_bytes()));
        let v = view(body, &rows);
        let canvas = paint(body, &typed(needle), &all);
        for (i, &pixel) in canvas.iter().enumerate() {
            if pixel == 0 {
                continue;
            }
            let x = (i as u32 % crate::palette_boxes::W) as i32;
            let y = (i as u32 / crate::palette_boxes::W) as i32;
            use nonos_toolkit::widgets::rect::contains;
            assert!(contains(v.field, x, y) || contains(v.at, x, y), "paint escaped at {x},{y}");
        }
    }
    set_scale(4);
}

#[test]
fn no_matches_are_visible_without_a_selectable_row() {
    let _g = serial();
    let all = entries();
    for q in [4, 8] {
        set_scale(q);
        let body = crate::palette_boxes::BODIES[0];
        let query = typed("jjjjj");
        let matches = matches(&all, query.needle());
        assert!(matches.is_empty());
        let v = view(body, &[]);
        assert_eq!(v.rows, 0);
        let canvas = paint(body, &query, &all);
        let x = v.at.x + v.at.w / 2;
        let y = v.at.y + v.at.h / 2;
        assert!(v.at.h > 0 && canvas[(y * crate::palette_boxes::W + x) as usize] != 0);
        assert_eq!(v.menu.hit(v.at, x as i32, y as i32), None);
    }
    set_scale(4);
}
