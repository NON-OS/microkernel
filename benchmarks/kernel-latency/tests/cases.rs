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

//! Every case run once on the machine of the test: each must finish with
//! every round checked, p50 at most p90. This is no figure, only the proof
//! that the timed paths work and refuse a wrong reply.

#[test]
fn every_case_runs_and_is_ordered() {
    let cases = kernel_latency_linux::measure();
    assert_eq!(cases.len(), 5);
    for (what, r, _) in cases {
        let (p50, p90) = r.unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(p50 <= p90, "{what}: p50 {p50} above p90 {p90}");
        assert!(p90 > 0, "{what}: a zero p90 means the clock did not move");
    }
}

#[test]
fn pinning_takes_a_real_cpu_and_refuses_one_past_the_mask() {
    // On a thread of its own, so the pin never reaches another test.
    let r = std::thread::spawn(|| {
        (
            kernel_latency_linux::pin_to(0),
            kernel_latency_linux::pin_to(1024),
            kernel_latency_linux::pin_to(usize::MAX),
        )
    })
    .join()
    .unwrap();
    assert_eq!(r, (Ok(()), Err(-22), Err(-22)));
}
