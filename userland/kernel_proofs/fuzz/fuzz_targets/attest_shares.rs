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

//! Any run of attestation asks from a few processes over time through the
//! machine's pace and each process's share (src/security/attest_doc/pace.rs,
//! as it ships): in every span the machine makes no more than BURST, plus a
//! document a REFILL_MS, plus the one a refill can add at its edge, and one
//! process takes no more than OWN_BURST plus one each OWN_REFILL_MS plus one.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/security/attest_doc/pace.rs"]
mod pace;

use pace::{Pace, Shares, BURST, OWN_BURST, OWN_REFILL_MS, REFILL_MS};

const GROUPS: u32 = 4;

fn within(times: &[u64], burst: u64, refill: u64, who: &str) {
    for (i, &from) in times.iter().enumerate() {
        for (j, &to) in times.iter().enumerate().skip(i) {
            let made = (j - i + 1) as u64;
            // A bucket full since long before `from` may spend its burst just
            // before a refill and the refill's turn just after it: one more.
            assert!(made <= burst + (to - from) / refill + 1, "{who}: {made} in [{from}, {to}]");
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let (mut pace, mut shares) = (Pace::new(), Shares::<4>::new());
    let mut now = 0u64;
    let mut all = Vec::new();
    let mut each: [Vec<u64>; GROUPS as usize] = Default::default();
    for step in data.chunks_exact(2).take(256) {
        now += u64::from(step[0]) * 37;
        let group = u32::from(step[1]) % GROUPS;
        if shares.take(group, now, &mut pace) {
            all.push(now);
            each[group as usize].push(now);
        }
    }
    within(&all, BURST, REFILL_MS, "the machine");
    for (g, times) in each.iter().enumerate() {
        within(times, OWN_BURST, OWN_REFILL_MS, &format!("process {g}"));
    }
});
