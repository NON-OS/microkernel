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

//! The links of a receipt chain (abi/receipt_chain.md, receipt_chain.toml)
//! the agent loop writes: link 1, the tests the owner approved, and link 6,
//! the outcome of each sealed test.

mod body;

pub use body::{link, results_body, tests_body, Origin, Ran, TestsLink, RESULTS, TESTS};
