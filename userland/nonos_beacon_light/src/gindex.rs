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

//! Generalized indices of the light client branches from Electra on. A
//! header from before Electra has other indices and is refused, not read
//! with these (domain.rs holds no earlier fork).

/// finalized_checkpoint.root in BeaconState.
pub const FINALIZED_ROOT: u64 = 169;
/// current_sync_committee in BeaconState.
pub const CURRENT_SYNC_COMMITTEE: u64 = 86;
/// next_sync_committee in BeaconState.
pub const NEXT_SYNC_COMMITTEE: u64 = 87;
/// execution_payload in BeaconBlockBody.
pub const EXECUTION_PAYLOAD: u64 = 25;
