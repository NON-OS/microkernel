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

//! Stack the membership regions and bind the device and tag lanes.

use alloc::vec::Vec;
use stark_proofs::crypto::stark::air::{Air, MultiMembership, Publics, RATE};
use stark_proofs::crypto::stark::air::{ShieldRegion, WiredMultiGen};
use stark_proofs::crypto::stark::field::Fp;
use stark_proofs::shield::wire::offsets;
use stark_proofs::shield::wire_class::{tie, Class};
use stark_proofs::shield::wire_pack::{groups_enforce, packed_groups, CAP};

use crate::params::{LOG_TRACE, MASK_COLUMNS, PAD_LOG};

use super::Built;

/// The four chains and the padding region.
const REGIONS: usize = 5;
const DEVICE: usize = 2;
const TAG: usize = 3;

pub(super) fn wire(chains: [MultiMembership; 4]) -> Option<Built> {
    /*
     * The padding: a region with no constraints, no pins and a zero witness,
     * stacked after the chains. It exists only so the trace is long enough for
     * FRI to fold three times; nothing reads it and nothing is bound to it.
     */
    let pad = Publics { log_t: PAD_LOG, words: Vec::new() };
    let mut traces: Vec<Vec<Fp>> = chains.iter().map(|c| c.trace()).collect();
    traces.push(pad.trace());
    let mut rows: Vec<usize> = chains.iter().map(Air::rows).collect();
    rows.push(Air::rows(&pad));
    let (off, span) = offsets(&rows);
    let classes: Vec<Class> =
        (1..=RATE).map(|lane| tie(&[(off[DEVICE], lane), (off[TAG], lane)])).collect();
    let groups = packed_groups(span, &classes, CAP);
    if !groups_enforce(&groups, &classes) {
        return None;
    }
    let mut regions: Vec<ShieldRegion> = chains.into_iter().map(ShieldRegion::Membership).collect();
    regions.push(ShieldRegion::Publics(pad));
    let kinds: Vec<usize> = (0..REGIONS).collect();
    let wired = WiredMultiGen::new_kinds(regions, &kinds, groups)
        .with_mask(MASK_COLUMNS)
        .with_ext_challenges();
    if Air::log_trace_len(&wired) != LOG_TRACE {
        return None;
    }
    Some(Built { wired, traces })
}
