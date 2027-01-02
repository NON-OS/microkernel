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

//! The nodes of both USB-C ports in an M5-shaped ADT, damaged by the byte
//! edits of the input: a port is taken only with each known window where
//! docs/apple/usb-ports.md has it, and every list it counts is whole entries.

#![no_main]

use apple_stage1_proofs::adt::{Adt, Lineage};
use apple_stage1_proofs::adt_usb::{
    find, DRD, DRD_LISTS, ENTRY, LIST_MAX, NEXT_PORT, NODES, PHY, PHY_LISTS, REST,
};
use apple_stage1_proofs::fixture::{at, bytes, m5_tree, node, set, strs, u64s, N};
use libfuzzer_sys::fuzz_target;
use std::sync::OnceLock;

fn part(path: &str, kind: &str, reg: &[(u64, u64)], lists: &[&'static str], port: usize) -> N {
    let by = port as u64 * NEXT_PORT;
    let reg: Vec<u64> = reg.iter().flat_map(|&(base, len)| [base + by, len]).collect();
    let mut props = vec![("compatible", strs(&[kind])), ("reg", u64s(&reg))];
    props.extend(lists.iter().map(|n| (*n, vec![0x5a; ENTRY])));
    node(path.rsplit('/').next().expect("a name"), props, vec![])
}

/// The tree, and where the nodes of the ports start.
fn seed() -> &'static (Vec<u8>, usize) {
    static SEED: OnceLock<(Vec<u8>, usize)> = OnceLock::new();
    SEED.get_or_init(|| {
        let drd: Vec<(u64, u64)> = DRD.into_iter().chain([(0x4_0281_0000, 0x4000); REST]).collect();
        let ports = NODES.iter().enumerate().flat_map(|(i, (phy, controller))| {
            [
                part(phy, "atc-phy,t8142", &PHY, &PHY_LISTS, i),
                part(controller, "usb-drd,t8142", &drd, &DRD_LISTS, i),
            ]
        });
        let ports: Vec<N> = ports.collect();
        let len: usize = ports.iter().map(|n| bytes(n).len()).sum();
        let mut tree = m5_tree();
        let io = at(&mut tree, &["arm-io"]);
        set(io, "ranges", u64s(&[0x4_0000_0000, 0x4_0000_0000, 0x1000_0000]));
        io.children = ports;
        // The ports go last, so their start is known from the end.
        let place = tree.children.iter().position(|c| c.props[0].1 == b"arm-io\0").expect("io");
        let io = tree.children.remove(place);
        tree.children.push(io);
        let blob = bytes(&tree);
        let start = blob.len() - len;
        (blob, start)
    })
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, edits)) = data.split_first() else { return };
    let (seed, ports) = seed();
    let mut blob = seed.clone();
    let from = if mode & 1 == 0 { *ports } else { 0 };
    for e in edits.chunks_exact(3) {
        let span = blob.len() - from;
        blob[from + usize::from(u16::from_le_bytes([e[0], e[1]])) % span] = e[2];
    }
    let Ok(adt) = Adt::new(&blob) else { return };
    for (port, (phy, drd)) in NODES.iter().enumerate() {
        let found = find(&adt, port);
        if edits.len() < 3 {
            assert!(matches!(found, Some(Ok(p)) if p.lists == PHY_LISTS.len() + DRD_LISTS.len()));
        }
        let Some(Ok(p)) = found else { continue };
        let of = |path| Lineage::<4>::of(&adt, path).expect("taken from it");
        let mut whole = 0;
        for (node, known, names) in
            [(of(phy), &PHY[..], &PHY_LISTS[..]), (of(drd), &DRD[..], &DRD_LISTS[..])]
        {
            for (i, &(base, len)) in known.iter().enumerate() {
                assert_eq!(node.reg(i), Ok((base + port as u64 * NEXT_PORT, len)));
            }
            let lists = names.iter().filter_map(|n| node.node().prop(n));
            whole += lists.filter(|l| l.len() <= LIST_MAX && l.len() % ENTRY == 0).count();
        }
        assert_eq!(whole, p.lists);
    }
});
