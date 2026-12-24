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

//! A listing published on this machine (OP_PUBLISH_LOCAL): read by the
//! market ingest (ingest.rs), kept by its store (keep.rs), and vouched for
//! once the person trusts its key (trust.rs); kept on disk across a restart
//! (disk_names.rs, disk_keys.rs, disk_restore.rs); and given each release
//! the chain names for it (follow.rs).

mod disk_kept;
mod disk_keys;
mod disk_names;
mod disk_restore;
mod follow;
mod ingest;
mod keep;
mod proof;
mod signer;
mod trust;
mod untrust;
