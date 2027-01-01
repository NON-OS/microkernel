//! The panel iBoot left, handed to the kernel: depth 32 as BGRX and depth
//! 30 as XRGB2101010, with its geometry and the rows the stage drew; none
//! for another depth, a panel with no base, or sizes past the handoff
//! fields.

use crate::boot_args::Video;
use crate::handoff::pixel_format;
use crate::handoff_fb::framebuffer;

fn panel(depth: u64) -> Video {
    Video { base: 0x10_0000_0000, display: 1, stride: 2560 * 4, width: 2560, height: 1664, depth }
}

#[test]
fn depth_32_and_depth_30_are_handed_over() {
    let fb = framebuffer(&panel(32), 120).unwrap();
    assert_eq!(
        (fb.pixel_format, fb.width, fb.height, fb.stride),
        (pixel_format::BGRX, 2560, 1664, 10240)
    );
    assert_eq!((fb.ptr, fb.size, fb.cursor_y), (0x10_0000_0000, 10240 * 1664, 120));
    // the depth word of iBoot carries flags above its low byte (Retina is one).
    let fb = framebuffer(&panel(0x1_0000 | 30), 2000).unwrap();
    assert_eq!((fb.pixel_format, fb.cursor_y), (pixel_format::XRGB2101010, 1664));
}

#[test]
fn another_depth_no_base_or_too_large_is_not() {
    for depth in [0, 16, 24, 31, 33, 64] {
        assert!(framebuffer(&panel(depth), 0).is_none(), "depth {depth}");
    }
    assert!(framebuffer(&Video { base: 0, ..panel(32) }, 0).is_none());
    assert!(framebuffer(&Video { width: 1 << 32, ..panel(32) }, 0).is_none());
    assert!(framebuffer(&Video { stride: u64::MAX, ..panel(30) }, 0).is_none());
}

#[test]
fn a_panel_whose_rows_do_not_hold_its_width_is_not() {
    // The kernel refuses a handoff with a framebuffer of any of these shapes.
    assert!(framebuffer(&Video { width: 0, ..panel(32) }, 0).is_none());
    assert!(framebuffer(&Video { height: 0, ..panel(32) }, 0).is_none());
    assert!(framebuffer(&Video { stride: 0, ..panel(32) }, 0).is_none());
    assert!(framebuffer(&Video { stride: 2560 * 4 - 4, ..panel(30) }, 0).is_none());
    assert!(framebuffer(&Video { stride: 2560 * 4, ..panel(30) }, 0).is_some(), "rows just held");
}
