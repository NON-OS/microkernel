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

//! What the client accepts of a TDX guest and what a passed check tells
//! it.

use super::advisory::Advisories;
use super::pck::SgxTcb;
pub use super::refusal::TdxRefusal;

/// One accepted release: the TD measurement and the three runtime
/// registers the firmware and the kernel extend at boot. RTMR 3 is left
/// to the running system and not compared.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TdxRelease {
    pub mrtd: [u8; 48],
    pub rtmr: [[u8; 48]; 3],
}

/// The client TDX policy. Every field is set by the client.
pub struct TdxPolicy<'a> {
    pub releases: &'a [TdxRelease],
    /// MRCONFIGID, MROWNER and MROWNERCONFIG, as the launch must set them.
    pub config: [[u8; 48]; 3],
    /// The lowest TEE_TCB_SVN, component by component.
    pub min_tee_tcb_svn: [u8; 16],
    /// The lowest platform TCB the PCK may be issued for.
    pub min_sgx_tcb: SgxTcb,
    /// The lowest ISVSVN of the quoting enclave.
    pub min_qe_svn: u16,
    /// Intel revocation lists, DER: the SGX Root CA list and the PCK
    /// Platform and Processor CA lists. Both links of a chain need a
    /// current list of their issuer.
    pub crls: &'a [&'a [u8]],
    /// The time of the check, in seconds since 1970, from the clock of the
    /// client.
    pub now: u64,
    /// Intel TCB Info for TDX, JSON as Intel serves it, for the FMSPC of
    /// the platform, and the Intel QE Identity for TDX.
    pub tcb_info: &'a [u8],
    pub qe_identity: &'a [u8],
    /// The PEM chain that signed both: the TCB Signing certificate and,
    /// optionally, the root.
    pub tcb_chain: &'a [u8],
    /// The lowest TCB evaluation data number either document may carry.
    pub min_tcb_evaluation: u32,
    /// The worst grade Intel may give the platform, the TDX module and the
    /// quoting enclave.
    pub worst_tcb: TcbGrade,
    /// Intel advisory numbers (`INTEL-SA-<number>`) the client refuses a
    /// platform, TDX module or quoting enclave to be open to, whatever its
    /// grade.
    pub refused_advisories: &'a [u32],
}

/// What Intel TCB Info says of a TCB level, best first. Every status other
/// than `UpToDate` and `OutOfDate` is `Unaccepted`, and no policy admits it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum TcbGrade {
    UpToDate,
    OutOfDate,
    Unaccepted,
}

#[derive(Clone, Copy, Debug)]
pub struct TdxVerdict {
    pub version: u16,
    pub tee_tcb_svn: [u8; 16],
    pub fmspc: [u8; 6],
    /// The worst of the platform, TDX module and quoting enclave grades.
    pub tcb: TcbGrade,
    /// The advisories the platform, TDX module and quoting enclave levels
    /// name.
    pub advisories: Advisories,
    pub release: usize,
    /// RTMR 3, reported as the running system left it.
    pub rtmr3: [u8; 48],
}
