// NONOS Operating System (AGPL-3.0-or-later)
//! The M5's arm-io node.

use super::*;

/// The M5's arm-io: the AIC, the power manager and the UART it reads, and a
/// stray node outside every window.
pub(super) fn arm_io() -> N {
    node(
        "arm-io",
        vec![
            ("compatible", strs(&["arm-io,t8142"])),
            ("#address-cells", u32v(2)),
            ("#size-cells", u32v(2)),
            // child 0 -> 0x2_1000_0000, 0x3_f000_0000 long; then a
            // second window, as the M5's has several.
            (
                "ranges",
                u64s(&[0, 0x2_1000_0000, 0x3_f000_0000, 0x4_0000_0000, 0x4_0000_0000, 0x1000]),
            ),
        ],
        vec![
            node(
                "aic",
                vec![
                    ("compatible", strs(&["aic,3"])),
                    ("reg", u64s(&[0x1_7100_0000, 0x1c_c000])),
                    ("aic-iack-offset", u64s(&[0x4_0000])),
                ],
                vec![],
            ),
            node(
                "pmgr",
                vec![
                    ("compatible", strs(&["pmgr1,t8142"])),
                    ("reg", u64s(&[0x1_7070_0000, 0xd_0000, 0x1_7828_0000, 0x8_0000])),
                ],
                vec![],
            ),
            node(
                "uart0",
                vec![
                    ("compatible", strs(&["uart-1,samsung"])),
                    ("reg", u64s(&[0x1_9520_0000, 0x4000])),
                ],
                vec![],
            ),
            node("stray", vec![("reg", u64s(&[0x3_f000_0000, 0x10]))], vec![]),
        ],
    )
}
