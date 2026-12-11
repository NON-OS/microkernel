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

//! Every refusal of a TDX quote, in the order the checks run.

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
    QeCollateral,
    QeIdentity,
    Signature,
    TcbLow,
    Seam,
    TcbInfo,
    TcbStatus,
    TcbAdvisory,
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
            R::QeCollateral => "tdx-qe-collateral",
            R::QeIdentity => "tdx-qe-identity",
            R::Signature => "tdx-signature",
            R::TcbLow => "tdx-tcb-low",
            R::Seam => "tdx-seam",
            R::TcbInfo => "tdx-tcb-info",
            R::TcbStatus => "tdx-tcb-status",
            R::TcbAdvisory => "tdx-tcb-advisory",
            R::Debug => "tdx-debug",
            R::ReportData => "tdx-report-data",
            R::Measurement => "tdx-measurement",
            R::Config => "tdx-config",
        }
    }
}
