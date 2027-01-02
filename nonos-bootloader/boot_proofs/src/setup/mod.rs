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

//! Kernel setup without the firmware: the table, the locks, the values being
//! edited, what a key does and the saved record, the real sources.

#[path = "../../../src/setup/facts.rs"]
pub mod facts;
#[path = "../../../src/setup/flow.rs"]
pub mod flow;
/// `listed` reads the tables of a real machine; the tests give them as bytes.
#[allow(dead_code)]
#[path = "../../../src/setup/iommu.rs"]
pub mod iommu;
#[path = "../../../src/setup/machine.rs"]
pub mod machine;
#[path = "../../../src/setup/model.rs"]
pub mod model;
#[path = "../../../src/setup/raise.rs"]
pub mod raise;
#[path = "../../../src/setup/review.rs"]
pub mod review;
#[path = "../../../src/setup/saved.rs"]
pub mod saved;
#[path = "../../../src/setup/start.rs"]
pub mod start;
#[path = "../../../src/setup/table.rs"]
pub mod table;
