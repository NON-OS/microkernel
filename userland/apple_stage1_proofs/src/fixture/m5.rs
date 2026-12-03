// NONOS Operating System (AGPL-3.0-or-later)
//! An M5's (t8142) tree, with the values the first stage reads.

use super::*;

mod arm_io;
use arm_io::arm_io;

/// The parts of an M5's tree the first stage reads, with its values.
pub fn m5_tree() -> N {
    let cpu = |i: u32, reg: u32, impl_base: u64, cluster: u32| {
        node(
            &format!("cpu{i}"),
            vec![
                ("reg", u32v(reg)),
                ("cluster-id", u32v(cluster)),
                ("cpu-impl-reg", u64s(&[impl_base, 0x9010])),
                // An M5 boots on its first P-core, MPIDR 0x100, not on cpu0.
                ("state", strs(&[if reg == 0x100 { "running" } else { "waiting" }])),
            ],
            vec![],
        )
    };
    node(
        "device-tree",
        vec![
            ("compatible", strs(&["J813AP", "Mac17,3", "AppleARM"])),
            ("#address-cells", u32v(2)),
            ("#size-cells", u32v(2)),
        ],
        vec![
            node(
                "chosen",
                vec![
                    ("dram-base", u64s(&[0x100_0000_0000])),
                    ("dram-size", u64s(&[0x6_0000_0000])),
                ],
                vec![],
            ),
            node(
                "cpus",
                vec![],
                vec![cpu(0, 0, 0x2_1005_0000, 0), cpu(6, 0x100, 0x2_1105_0000, 1)],
            ),
            arm_io(),
        ],
    )
}
