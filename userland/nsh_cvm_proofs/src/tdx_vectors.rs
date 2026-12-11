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
use nsh_cvm::tdx::{TcbGrade, TdxPolicy, TdxRelease};

pub const V4: &[u8] = include_bytes!("../vectors/tdx/v4-td10.quote");
pub const V5: &[u8] = include_bytes!("../vectors/tdx/v5-td15.quote");
pub const V5_BODY4: &[u8] = include_bytes!("../vectors/tdx/v5-body4.quote");

/// The Intel SGX Root CA list and the PCK Platform and Processor CA lists,
/// as Intel served them (vectors/tdx/SOURCES.md).
pub const ROOT_CRL: &[u8] = include_bytes!("../vectors/tdx/crl/root.crl");
pub const PLATFORM_CRL: &[u8] = include_bytes!("../vectors/tdx/crl/pck-platform.crl");
pub const PROCESSOR_CRL: &[u8] = include_bytes!("../vectors/tdx/crl/pck-processor.crl");
pub const INTEL_CRLS: [&[u8]; 3] = [ROOT_CRL, PLATFORM_CRL, PROCESSOR_CRL];
/// Intel TCB Info for TDX for the FMSPC of each recorded quote, and the
/// chain that signed it, as Intel served them (vectors/tdx/SOURCES.md).
pub const TCB_V4: &[u8] = include_bytes!("../vectors/tdx/collateral/tcb-B0C06F000000.json");
pub const TCB_V5: &[u8] = include_bytes!("../vectors/tdx/collateral/tcb-90C06F000000.json");
pub const TCB_CHAIN: &[u8] = include_bytes!("../vectors/tdx/collateral/tcb-chain.pem");
/// The Intel QE Identity for TDX, signed under the same chain.
pub const QE_IDENTITY: &[u8] = include_bytes!("../vectors/tdx/collateral/qe-identity.json");
/// 2026-12-11 00:00:00 UTC: inside every list and every collateral file.
pub const TDX_NOW: u64 = 1_796_947_200;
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

/// The TCB Info for the platform of `q`.
pub fn tcb_info(q: &[u8]) -> &'static [u8] {
    if q[0] == 4 {
        TCB_V4
    } else {
        TCB_V5
    }
}

/// A policy that accepts exactly `releases`, with `q` launch configuration,
/// TCB Info, every minimum at zero, and an `OutOfDate` TCB admitted: Intel
/// rates the version 4 platform `OutOfDate` at evaluation 20.
pub fn policy<'a>(releases: &'a [TdxRelease], q: &[u8]) -> TdxPolicy<'a> {
    TdxPolicy {
        releases,
        config: config(q),
        min_tee_tcb_svn: [0; 16],
        min_sgx_tcb: SgxTcb::default(),
        min_qe_svn: 0,
        crls: &INTEL_CRLS,
        now: TDX_NOW,
        tcb_info: tcb_info(q),
        qe_identity: QE_IDENTITY,
        tcb_chain: TCB_CHAIN,
        min_tcb_evaluation: 0,
        worst_tcb: TcbGrade::OutOfDate,
        refused_advisories: &[],
    }
}
