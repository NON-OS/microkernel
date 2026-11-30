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

//! Raw network access is a lab build's alone. `RawNetInject` puts packets
//! the stack never built on the wire, under any source and port, and
//! `RawNetCapture` reads every frame the card hears, other hosts' among
//! them: a scanner and a sniffer. A capsule holding either can fingerprint
//! the network it sits on and the people on it. So a kernel built without
//! `nonos-lab-raw-net` withholds both from every capsule, whatever its signed
//! manifest asks; the build refuses that feature beside `nonos-release` or
//! `nonos-production` (src/lib.rs). It is applied where every verified
//! capsule's caps are set (profile_gate.rs), so a capsule added later is held
//! to it too. Pure: `kernel_proofs` mounts it.

/// `Capability::RawNetInject` and `Capability::RawNetCapture`, restated so
/// the rule stays pure.
pub(crate) const RAW_NET: u64 = 1 << 46 | 1 << 47;

/// `requested` with the raw network bits withheld, unless `lab`.
pub(crate) const fn spawn_lab_mask(requested: u64, lab: bool) -> u64 {
    if lab {
        requested
    } else {
        requested & !RAW_NET
    }
}
