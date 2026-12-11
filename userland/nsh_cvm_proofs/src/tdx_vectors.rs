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

//! The recorded TDX quotes (vectors/tdx/SOURCES.md), and the policy each
//! passes under, built from its own TD report.

use nsh_cvm::tdx::pck::SgxTcb;
use nsh_cvm::tdx::{TdxPolicy, TdxRelease};

pub const V4: &[u8] = include_bytes!("../vectors/tdx/v4-td10.quote");
pub const V5: &[u8] = include_bytes!("../vectors/tdx/v5-td15.quote");
pub const V5_BODY4: &[u8] = include_bytes!("../vectors/tdx/v5-body4.quote");

/// The Intel SGX Root CA list and the PCK Platform and Processor CA lists,
/// as Intel served them (vectors/tdx/SOURCES.md).
pub const ROOT_CRL: &[u8] = include_bytes!("../vectors/tdx/crl/root.crl");
pub const PLATFORM_CRL: &[u8] = include_bytes!("../vectors/tdx/crl/pck-platform.crl");
pub const PROCESSOR_CRL: &[u8] = include_bytes!("../vectors/tdx/crl/pck-processor.crl");
pub const INTEL_CRLS: [&[u8]; 3] = [ROOT_CRL, PLATFORM_CRL, PROCESSOR_CRL];
/// 2026-12-10 00:00:00 UTC: inside every list.
pub const TDX_NOW: u64 = 1_796_860_800;
/// 2027-01-08 22:27:03 UTC, the nextUpdate of the Platform CA list.
pub const PLATFORM_NEXT: u64 = 1_799_447_223;

/// Where the TD report starts in a quote of each version.
pub fn body_at(quote: &[u8]) -> usize {
    if quote[0] == 4 {
        48
    } else {
        54
    }
}

fn f48(q: &[u8], at: usize) -> [u8; 48] {
    q[body_at(q) + at..body_at(q) + at + 48].try_into().unwrap()
}

pub fn release(q: &[u8]) -> TdxRelease {
    TdxRelease { mrtd: f48(q, 136), rtmr: [f48(q, 328), f48(q, 376), f48(q, 424)] }
}

pub fn config(q: &[u8]) -> [[u8; 48]; 3] {
    [f48(q, 184), f48(q, 232), f48(q, 280)]
}

pub fn report_data(q: &[u8]) -> [u8; 64] {
    let at = body_at(q) + 520;
    q[at..at + 64].try_into().unwrap()
}

/// A policy that accepts exactly `releases`, with `q` launch configuration
/// and every minimum at zero.
pub fn policy<'a>(releases: &'a [TdxRelease], q: &[u8]) -> TdxPolicy<'a> {
    TdxPolicy {
        releases,
        config: config(q),
        min_tee_tcb_svn: [0; 16],
        min_sgx_tcb: SgxTcb::default(),
        min_qe_svn: 0,
        crls: &INTEL_CRLS,
        now: TDX_NOW,
    }
}
