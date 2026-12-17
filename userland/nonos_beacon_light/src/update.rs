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

//! What a beacon node sends a light client, after parse: a bootstrap at a
//! trusted root, and an update signed by a sync committee. A finality
//! update is an update with no next committee.

use crate::committee::{SyncCommittee, COMMITTEE};
use crate::header::LightHeader;

pub struct Bootstrap {
    pub header: LightHeader,
    pub committee: SyncCommittee,
    pub committee_branch: [[u8; 32]; 6],
}

pub struct Aggregate {
    pub bits: [u8; COMMITTEE / 8],
    pub signature: [u8; 96],
    pub signature_slot: u64,
}

pub struct Update {
    pub attested: LightHeader,
    pub next: Option<(SyncCommittee, [[u8; 32]; 6])>,
    pub finalized: LightHeader,
    pub finality_branch: [[u8; 32]; 7],
    pub aggregate: Aggregate,
}
