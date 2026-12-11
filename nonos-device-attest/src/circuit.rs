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

//! The circuit: four Poseidon chains in four membership regions, and one wire.
//!
//! | region | row 0, pinned | private | pinned at the checkpoint |
//! |---|---|---|---|
//! | bootloader | lane 0 leaf domain, lane 5 kind 3, lane 7 zero | digest, slot + 1, path in B | B |
//! | kernel | lane 0 leaf domain, lane 5 kind 0, lane 7 zero | digest, slot + 1, path in P | P |
//! | device | lane 0 device domain, lanes 5 to 7 zero | `s`, path in R | R |
//! | tag | lane 0 tag domain, lanes 5 and 6 the scope, lane 7 zero | `s` | t |
//!
//! Row 0 of an opening is the first compression, `[node, sibling]`: the pinned
//! lanes fix the domain and the kind, lanes 1 to 4 carry the private digest,
//! and a slot chain witnesses lane 6 as slot + 1, which the path fixes since
//! enrolment writes each leaf with its own slot. The kind is never witnessed:
//! a bootloader slot cannot open as a kernel, nor a padding slot (kind 2) as either.
//!
//! The one binding between regions is `s`: lanes 1 to 4 of row 0 in the device
//! region equal the same lanes in the tag region, so the tag is the enrolled
//! device and those of no other secret.

mod chains;
mod layout;

use alloc::vec::Vec;
use stark_proofs::crypto::stark::air::{WiredMultiGen, RATE};
use stark_proofs::crypto::stark::field::Fp;

use crate::domain::{DEVICE_DOMAIN, KIND_BOOTLOADER, KIND_KERNEL, TAG_DOMAIN};
use crate::params::{BOOT_DEPTH, KERNEL_DEPTH};
use crate::statement::Statement;
use crate::witness::Witness;

use chains::{blank, chain, opening, slot_chain};
use layout::wire;

pub struct Built {
    pub wired: WiredMultiGen,
    pub traces: Vec<Vec<Fp>>,
}

/*
 * What a dishonest prover writes where the circuit pins something else. The
 * honest builder never differs from the pins, so a tamper test that used it
 * would be refused by the root check and prove nothing about the pin it names.
 * Tests set these to model the attacker; production passes the default.
 */
#[derive(Default, Clone, Copy)]
pub(crate) struct Forge {
    /// The kind written into the bootloader chain lane 5.
    pub boot_kind: Option<u64>,
    /// The secret written into the tag region.
    pub tag_secret: Option<[Fp; RATE]>,
}

/*
 * Build the circuit for `st`. With a witness it is the prover, traces filled;
 * without, it is the shape of the verifier, whose constraints, boundaries and
 * periodic columns depend on the statement alone.
 */
pub fn build(st: &Statement, w: Option<&Witness>) -> Option<Built> {
    build_with(st, w, Forge::default())
}

pub(crate) fn build_with(st: &Statement, w: Option<&Witness>, forge: Forge) -> Option<Built> {
    let z = Fp::ZERO;
    let s = w.map(|w| w.secret).unwrap_or([z; RATE]);
    let device_path = match w {
        Some(w)
            if w.device.siblings.len() == st.device_depth
                && w.device.right.len() == st.device_depth =>
        {
            w.device.clone()
        }
        Some(_) => return None,
        None => blank(st.device_depth),
    };
    let dev = Fp::from_u64(DEVICE_DOMAIN);
    let tg = Fp::from_u64(TAG_DOMAIN);
    let (e0, e1) = (st.scope[0], st.scope[1]);
    let ts = forge.tag_secret.unwrap_or(s);

    let chains = [
        slot_chain(
            KIND_BOOTLOADER,
            forge.boot_kind.unwrap_or(KIND_BOOTLOADER),
            w.map(|w| &w.bootloader),
            BOOT_DEPTH,
            st.boot_root,
        )?,
        slot_chain(KIND_KERNEL, KIND_KERNEL, w.map(|w| &w.kernel), KERNEL_DEPTH, st.kernel_root)?,
        chain(
            opening([dev, s[0], s[1], s[2]], [s[3], z, z, z], &device_path, st.device_root),
            &[(0, dev), (5, z), (6, z), (7, z)],
            st.device_root,
        ),
        chain(
            opening([tg, ts[0], ts[1], ts[2]], [ts[3], e0, e1, z], &blank(0), st.tag),
            &[(0, tg), (5, e0), (6, e1), (7, z)],
            st.tag,
        ),
    ];

    wire(chains)
}
