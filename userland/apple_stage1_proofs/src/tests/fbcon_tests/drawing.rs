// NONOS Operating System (AGPL-3.0-or-later)
//! Console drawing: a glyph at twice its size, the white of each depth, text
//! wrapping and stopping at the last row, and numbers drawn as their digits.

use super::*;

#[test]
fn a_glyph_is_drawn_at_twice_its_size() {
    let mut buf = fb();
    let mut c = Console::new(&mut buf, W, H, STRIDE * 4, 30).unwrap();
    // Not mirror-symmetric, so a glyph drawn back to front is caught.
    c.write(b"F");
    let bitmap = glyph(b'F');
    for y in 0..CELL_H {
        for x in 0..CELL_W {
            let on = bitmap[y / 2] & (0x80 >> (x / 2)) != 0;
            let want = if on { 0x3fff_ffff } else { 0 };
            assert_eq!(buf[y * STRIDE + x], want, "({x}, {y})");
        }
    }
    assert!(buf[..CELL_H * STRIDE].iter().any(|p| *p != 0), "something was drawn");
    assert!(buf[CELL_H * STRIDE..].iter().all(|p| *p == 0), "nothing below the first row");
}

#[test]
fn an_eight_bit_panel_gets_its_own_white() {
    let mut buf = fb();
    Console::new(&mut buf, W, H, STRIDE * 4, 32).unwrap().write(b"#");
    assert!(buf.iter().all(|p| *p == 0 || *p == 0x00ff_ffff));
    assert!(buf.contains(&0x00ff_ffff));
}

#[test]
fn text_wraps_and_stops_at_the_last_row() {
    let mut buf = fb();
    let mut c = Console::new(&mut buf, W, H, STRIDE * 4, 30).unwrap();
    assert_eq!((c.columns(), c.rows()), (8, 2));
    c.write(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    // Sixteen cells hold A to P; nothing of Q on.
    let mut expect = fb();
    Console::new(&mut expect, W, H, STRIDE * 4, 30).unwrap().write(b"ABCDEFGH\nIJKLMNOP");
    assert_eq!(buf, expect);
    // The four pixels past the width of each row are never touched.
    for y in 0..H {
        assert!(buf[y * STRIDE + W..(y + 1) * STRIDE].iter().all(|p| *p == 0));
    }
}

#[test]
fn newlines_past_the_last_row_draw_nothing() {
    let mut buf = fb();
    Console::new(&mut buf, W, H, STRIDE * 4, 30).unwrap().write(b"A\nB\nC\nD");
    let mut expect = fb();
    Console::new(&mut expect, W, H, STRIDE * 4, 30).unwrap().write(b"A\nB");
    assert_eq!(buf, expect);
}

#[test]
fn numbers_draw_as_their_digits() {
    let (mut a, mut b) = (fb(), fb());
    let mut c = Console::new(&mut a, W, H, STRIDE * 4, 30).unwrap();
    c.hex(0x8142);
    c.write(b" ");
    c.dec(24576);
    Console::new(&mut b, W, H, STRIDE * 4, 30).unwrap().write(b"0x8142 24576");
    assert_eq!(a, b);
    let (mut z, mut y) = (fb(), fb());
    let mut c = Console::new(&mut z, W, H, STRIDE * 4, 30).unwrap();
    c.hex(0);
    c.dec(0);
    Console::new(&mut y, W, H, STRIDE * 4, 30).unwrap().write(b"0x00");
    assert_eq!(z, y);
}
