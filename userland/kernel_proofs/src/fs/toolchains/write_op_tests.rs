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

//! No path to a disk write past the guarded one: no driver write renamed
//! on import, and each driver write op sent only by its own driver client
//! or the block wire of the disk rows, the constant kept inside it.

use super::sites_tests::files;
use crate::proofs_8::transport_takeover::text::code;

/// The files under src/ that name `word` as a whole word outside `//` lines.
fn naming(word: &str) -> Vec<String> {
    let whole = |text: &str| {
        let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        text.match_indices(word).any(|(at, _)| {
            let before = text[..at].chars().next_back().is_none_or(|c| !ident(c));
            before && text[at + word.len()..].chars().next().is_none_or(|c| !ident(c))
        })
    };
    let read = |f: &String| std::fs::read_to_string(format!("../../src/{f}")).expect("a source");
    let lines = |t: String| -> String {
        t.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n")
    };
    files(word).into_iter().filter(|f| whole(&lines(read(f)))).collect()
}

#[test]
fn no_driver_write_is_renamed_on_import() {
    assert_eq!(files("write_blocks as"), Vec::<String>::new(), "write_blocks renamed");
    assert_eq!(files("write_lbas as"), Vec::<String>::new(), "write_lbas renamed");
}

#[test]
fn each_write_op_is_sent_only_by_its_own_driver_or_the_block_wire() {
    let ops = |d: &str| {
        let p = format!("hardware/{d}_capsule/protocol");
        [format!("{p}/mod.rs"), format!("{p}/ops.rs")]
    };
    let mut blocks: Vec<String> =
        ["ahci", "nvme", "virtio_blk"].iter().flat_map(|d| ops(d)).collect();
    blocks.extend(
        [
            "ahci_capsule/client/write_blocks.rs",
            "nvme_capsule/client/native.rs",
            "virtio_blk_capsule/client/write_blocks.rs",
        ]
        .map(|f| format!("hardware/{f}")),
    );
    blocks.sort();
    assert_eq!(naming("OP_WRITE_BLOCKS"), blocks, "a write op sent past the disk rows");
    let usb = ["hardware/usb_msc_capsule/io.rs", "hardware/usb_msc_capsule/protocol.rs"];
    assert_eq!(naming("OP_BLK_WRITE"), usb, "a USB write op sent past the disk rows");
    let wire = ["hardware/block_device/wire/header.rs", "hardware/block_device/wire/native.rs"];
    assert_eq!(naming("OP_WRITE"), wire, "a wire write op sent past the disk rows");
}

#[test]
fn each_write_op_is_kept_inside_its_driver() {
    for d in ["ahci", "nvme", "virtio_blk"] {
        let f = format!("../../src/hardware/{d}_capsule/protocol/ops.rs");
        let text = code(&std::fs::read_to_string(&f).expect("ops"));
        assert!(text.contains(&code("pub(in super::super) const OP_WRITE_BLOCKS")), "{d} widened");
    }
    let usb = include_str!("../../../../../src/hardware/usb_msc_capsule/protocol.rs");
    assert!(code(usb).contains(&code("pub(super) const OP_BLK_WRITE")));
    let wire = include_str!("../../../../../src/hardware/block_device/wire/header.rs");
    assert!(code(wire).contains(&code("pub(super) const OP_WRITE: u16")));
}
