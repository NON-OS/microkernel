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

// The aarch64 message bind shares the vectors of an MSI-X claim as x86 does
// (src/hardware/broker/irq/aarch64/message): at most 16 vectors from the
// grant table every line and message bind of the machine draws on, every
// entry asked for programmed with the message of one of them, and each
// entry masked and zeroed with the vector it shares.

extern crate std;

use std::collections::BTreeSet;

use super::msix_share::{entries_of, granted, vector_for, MSIX_CLAIM_MAX};

const DIR: &str = "../../../../../../src/hardware/broker/irq/aarch64";
const MOD: &str = include_str!("../../../../../../src/hardware/broker/irq/aarch64/message/mod.rs");
const BIND: &str =
    include_str!("../../../../../../src/hardware/broker/irq/aarch64/message/bind.rs");
const PROGRAM: &str =
    include_str!("../../../../../../src/hardware/broker/irq/aarch64/message/program.rs");
const SILENCE: &str =
    include_str!("../../../../../../src/hardware/broker/irq/aarch64/message/silence.rs");
const PENDING: &str = include_str!("../../../../../../src/hardware/broker/irq/aarch64/pending.rs");
const EVENTS: &str = include_str!("../../../../../../src/arch/aarch64/gic/its/state.rs");

/// The grant table of aarch64 (pending.rs) and the entries one bind may ask
/// for, every event of a device (its/vectors.rs, 1 << EVENT_BITS).
const GRANTS: usize = 128;
const MOST_ASKED: usize = 32;

#[test]
fn the_tables_are_the_sizes_these_proofs_hold() {
    assert!(PENDING.contains("pub(super) const MAX_GRANTS: usize = 128;"), "{DIR}/pending.rs");
    assert!(EVENTS.contains("pub(super) const EVENT_BITS: u32 = 5;"), "its/state.rs");
}

#[test]
fn a_claim_takes_at_most_sixteen_of_the_grants() {
    for asked in 1..=MOST_ASKED {
        let n = granted(asked);
        assert!(n >= 1 && n <= MSIX_CLAIM_MAX && n <= asked, "a bind asking {asked} is given {n}");
    }
    // Four claims at the largest left the table full before; now they hold half.
    assert_eq!(4 * granted(MOST_ASKED), GRANTS / 2);
}

#[test]
fn every_entry_is_programmed_and_silenced_with_one_vector_of_its_claim() {
    for asked in 1..=MOST_ASKED {
        let n = granted(asked);
        for table in [asked as u16, 32, 2048] {
            let mut silenced = BTreeSet::new();
            for v in 0..n as u16 {
                for e in entries_of(v, table, asked) {
                    assert_eq!(
                        vector_for(usize::from(e), n),
                        usize::from(v),
                        "entry {e} of {asked}"
                    );
                    assert!(usize::from(e) < asked, "entry {e} past the {asked} programmed");
                    assert!(silenced.insert(e), "entry {e} silenced twice");
                }
            }
            assert_eq!(silenced.len(), asked, "{asked} entries in a table of {table}");
        }
    }
}

#[test]
fn the_bind_program_and_silence_use_the_share() {
    assert!(MOD.contains("#[path = \"../../bind/msix_share.rs\"]\nmod msix_share;"));
    assert!(BIND.contains("let count = super::msix_share::granted(asked);"));
    assert!(BIND.contains("        count,\n        asked,\n"));
    assert!(BIND.contains("asked {} MSI-X vectors, given {}: its other entries share them"));
    // Every entry asked for gets a message, not only one per vector given.
    assert!(PROGRAM.contains(
        "(0..b.asked).map(|i| MsiMessage { address, data: b.vectors[vector_for(i, b.count)].data });"
    ));
    assert!(PROGRAM.contains("run(handle, &msix, b.asked as u16, messages)"));
    assert!(SILENCE.contains("for e in entries_of(i as u16, msix.vector_count(), b.asked) {"));
}
