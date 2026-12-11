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

//! What the client accepts of a TDX guest, what a passed check tells it,
//! and every refusal, in the order the checks run.

use super::pck::SgxTcb;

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
}

#[derive(Clone, Copy, Debug)]
pub struct TdxVerdict {
    pub version: u16,
    pub tee_tcb_svn: [u8; 16],
    pub fmspc: [u8; 6],
    pub release: usize,
    /// RTMR 3, reported as the running system left it.
    pub rtmr3: [u8; 48],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TdxRefusal {
    Format,
    Version,
    KeyType,
    Tee,
    QeVendor,
    Body,
    CertData,
    PckChain,
    Revocation,
    Revoked,
    QeSignature,
    QeBinding,
    QeIdentity,
    Signature,
    TcbLow,
    Seam,
    Debug,
    ReportData,
    Measurement,
    Config,
}

impl TdxRefusal {
    /// The name the client shows, `POLICY (tdx-<name>)`.
    pub fn name(self) -> &'static str {
        use TdxRefusal as R;
        match self {
            R::Format => "tdx-format",
            R::Version => "tdx-version",
            R::KeyType => "tdx-key-type",
            R::Tee => "tdx-tee",
            R::QeVendor => "tdx-qe-vendor",
            R::Body => "tdx-body",
            R::CertData => "tdx-cert-data",
            R::PckChain => "tdx-pck-chain",
            R::Revocation => "tdx-revocation",
            R::Revoked => "tdx-revoked",
            R::QeSignature => "tdx-qe-signature",
            R::QeBinding => "tdx-qe-binding",
            R::QeIdentity => "tdx-qe-identity",
            R::Signature => "tdx-signature",
            R::TcbLow => "tdx-tcb-low",
            R::Seam => "tdx-seam",
            R::Debug => "tdx-debug",
            R::ReportData => "tdx-report-data",
            R::Measurement => "tdx-measurement",
            R::Config => "tdx-config",
        }
    }
}
