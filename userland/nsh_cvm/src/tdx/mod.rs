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

//! Intel TDX: the quote, the quoting enclave that vouched for its key, the
//! PCK chain to the pinned Intel SGX root, and the TD report.

pub mod advisory;
pub mod bind;
mod check;
pub mod fields;
pub mod pck;
pub mod pem;
mod policy;
pub mod quote;
mod refusal;
mod revoke;
mod sgx_ext;
pub mod sigdata;
pub mod tcb;

pub use check::{check, INTEL_QE_MRSIGNER, TDX_QE_PROD_ID};
pub use policy::{TcbGrade, TdxPolicy, TdxRefusal, TdxRelease, TdxVerdict};
pub use revoke::judge as revocation;
