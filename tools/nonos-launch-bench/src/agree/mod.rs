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

//! The kernel verifiers and the offline verifier of nonos-sign held to one
//! verdict on every release vector (nonos-sign/tests/vectors). Each vector
//! is put back into the chain it came from, a trust anchor policy, a
//! certificate and for a manifest vector its manifest, and both sides run
//! that chain: same accept or refuse, and on refusal the same rule.

mod chain;
mod edge_tests;
mod kernel_side;
mod rule;
mod sign_side;
mod tests;
mod vectors;
