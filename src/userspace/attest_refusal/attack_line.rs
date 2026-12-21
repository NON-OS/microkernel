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

//! The line of the attack suite for each refusal case:
//! `[ATTACK] trailer-<case> refused: <the gate reason>`, or `ESCAPED` when
//! the spawn gate admitted it. The reason comes from the verifier the gate
//! runs, over the same trailer, ELF and caps. A spawn refused before that
//! gate gets an `[ATTACK-NOTE]` and no verdict.

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;
use crate::security::capsule_attest::{verify_measured, AttestError, MeasuredImage};
use crate::sys::serial::Line;

pub(super) fn attack_name(case: &[u8]) -> &'static [u8] {
    match case {
        b"flip" => b"trailer-flip",
        b"extra_cap" => b"trailer-extra-cap",
        b"kernel_kind" => b"trailer-kernel-kind",
        b"stale_epoch" => b"trailer-stale-epoch",
        _ => b"trailer-unknown",
    }
}

pub(super) fn attack_line<T>(
    case: &[u8],
    spawned: &Result<T, SpawnError>,
    trailer: &[u8],
    elf: &[u8],
    caps: u64,
) {
    let (refused, how, code) = match spawned {
        Ok(_) => (false, "the spawn gate admitted it", None),
        Err(SpawnError::AttestationRejected) => {
            match verify_measured(trailer, &MeasuredImage::of(elf), caps) {
                Err(e @ AttestError::ProofRefused(c)) => (true, e.as_str(), Some(c)),
                Err(e) => (true, e.as_str(), None),
                Ok(_) => (true, "the spawn gate", None),
            }
        }
        Err(other) => return untried(case, other),
    };
    // One line: the judge of the attack suite reads it (nonos-ci/attack_suite).
    let mut l = Line::new();
    l.str(b"[ATTACK] ").str(attack_name(case));
    l.str(if refused { b" refused: " } else { b" ESCAPED: " }).str(how.as_bytes());
    if let Some(c) = code {
        l.str(b" code ").dec(u64::from(c));
    }
    l.end();
}

/*
 * A spawn refused before the attestation gate never put the trailer to it:
 * that is no verdict on this attack, so no [ATTACK] line is written and the
 * judge reports the row as never attempted. Counted as refused, it hid a
 * fixture the peer gate turned away as a proven row.
 */
fn untried(case: &[u8], why: &SpawnError) {
    let mut l = Line::new();
    l.str(b"[ATTACK-NOTE] ").str(attack_name(case));
    l.str(b" not tried: the spawn was refused before the attestation gate: ");
    l.str(alloc::format!("{:?}", why).as_bytes()).end();
}
