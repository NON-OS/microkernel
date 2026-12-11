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

//! The fast IPI request an Apple core sends another through its own
//! IMP-DEF registers: the local register within the cluster of the sender, the
//! global one across clusters. This file only computes the value.

/// Which IMP-DEF register a fast IPI is requested through, and the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FastIpi {
    /// IPI_RR_LOCAL_EL1 (s3_5_c15_c0_0): a CPU in the cluster of the sender.
    Local(u64),
    /// IPI_RR_GLOBAL_EL1 (s3_5_c15_c0_1): any CPU, its cluster named.
    Global(u64),
}

/// The request that sends a fast IPI from the CPU with affinity `own` to the
/// one with affinity `target`. MPIDR Aff0 is the CPU within its cluster and
/// Aff1 the cluster; the request takes the CPU in bits 7:0 and the cluster in
/// 23:16. `local` is whether the core has the local register (M1 and later).
pub fn fast_ipi(own: u64, target: u64, local: bool) -> FastIpi {
    let cpu = target & 0xff;
    let cluster = (target >> 8) & 0xff;
    if local && (own >> 8) & 0xff == cluster {
        FastIpi::Local(cpu)
    } else {
        FastIpi::Global(cpu | (cluster << 16))
    }
}
