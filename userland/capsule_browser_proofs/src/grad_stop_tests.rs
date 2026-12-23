// NONOS Operating System (AGPL-3.0-or-later)
//! A gradient's color between two stops mixes them by distance, and its
//! table runs from the first stop's color to the last's.

#[path = "../../capsule_browser/src/browser/paint/grad/stops.rs"]
mod stops;

const RED: u32 = 0xffff_0000;
const BLUE: u32 = 0xff00_00ff;

#[test]
fn a_color_between_stops_is_their_mix() {
    let s = [(RED, 0.0), (BLUE, 1.0)];
    assert_eq!(stops::color_at(&s, 0.5), 0xff7f_007f);
    assert_eq!(stops::color_at(&s, -1.0), RED);
    assert_eq!(stops::color_at(&s, 2.0), BLUE);
    let three = [(RED, 0.0), (RED, 0.5), (BLUE, 1.0)];
    assert_eq!(stops::color_at(&three, 0.25), RED);
    assert_eq!(stops::color_at(&three, 0.75), 0xff7f_007f);
}

#[test]
fn the_table_samples_both_ends() {
    let t = stops::table(&[(RED, 0.0), (BLUE, 1.0)], 4);
    assert_eq!(t.len(), 5);
    assert_eq!((t[0], t[2], t[4]), (RED, 0xff7f_007f, BLUE));
}
