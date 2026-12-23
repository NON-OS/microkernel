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

//! The tests of the EDID readers, one module per block kind and feature.

mod base_tests;
mod cta_tests;
mod displayid_tests;
mod displayid_v13_tests;
mod displayid_v2_more_tests;
mod dtd_tests;
mod eeodb_tests;
mod established_tests;
mod hostile_tests;
mod loader_tests;
mod native_tests;
mod noise_tests;
mod range_tests;
mod size_tests;
mod standard_tests;
mod svd_tests;
mod sweep;
mod text_tests;
mod tile_tests;
mod tmds_tests;
mod vic_tests;
