// NONOS Operating System (AGPL-3.0-or-later)
//! Console refusals of framebuffers it cannot draw or whose sizes do not fit,
//! and the drawn byte count staying inside the framebuffer.

use super::*;

#[test]
fn a_framebuffer_this_console_cannot_draw_is_refused() {
    let mut buf = fb();
    for depth in [16u64, 24, 0, 0x1e00] {
        assert!(Console::new(&mut buf, W, H, STRIDE * 4, depth).is_none(), "depth {depth:#x}");
    }
    assert!(Console::new(&mut buf, W, H, STRIDE * 4 + 2, 30).is_none(), "stride not whole pixels");
    assert!(Console::new(&mut buf, W, H + 1, STRIDE * 4, 30).is_none(), "taller than the buffer");
    let mut roomy = vec![0u32; STRIDE * H + 64];
    assert!(
        Console::new(&mut roomy, STRIDE + 1, H, STRIDE * 4, 30).is_none(),
        "wider than its stride"
    );
    assert!(Console::new(&mut buf, 0, H, STRIDE * 4, 30).is_none());
    assert!(Console::new(&mut buf, W, 0, STRIDE * 4, 30).is_none());
    assert!(
        Console::new(&mut buf, W, H, STRIDE * 4, 0x101e).is_some(),
        "only depth's low byte counts"
    );
}

#[test]
fn what_was_drawn_lies_inside_the_bytes_reported() {
    // Exactly as long as the sizes need: the last row ends at its width,
    // short of a whole stride.
    let mut buf = vec![0u32; (H - 1) * STRIDE + W];
    let len = buf.len();
    let mut c = Console::new(&mut buf, W, H, STRIDE * 4, 30).unwrap();
    assert_eq!(c.drawn_bytes(), CELL_H * STRIDE * 4, "the first row before anything");
    c.write(b"#");
    assert_eq!(c.drawn_bytes(), CELL_H * STRIDE * 4);
    c.write(b"\n");
    assert_eq!(c.drawn_bytes(), len * 4, "the last row, cut at the framebuffer's end");
    c.write(b"########");
    c.write(b"\n#");
    assert_eq!(c.drawn_bytes(), len * 4, "never past it");
    let touched = buf.iter().rposition(|p| *p != 0).unwrap();
    assert!(touched < len);
    let mut once = vec![0u32; len];
    let mut c = Console::new(&mut once, W, H, STRIDE * 4, 30).unwrap();
    c.write(b"#");
    let drawn = c.drawn_bytes() / 4;
    assert!(once[drawn..].iter().all(|p| *p == 0), "nothing past the first row's bytes");
    assert!(once[..drawn].iter().any(|p| *p != 0));
}
