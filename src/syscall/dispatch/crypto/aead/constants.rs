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

//! AEAD syscall constants: algorithm numbers for ChaCha20-Poly1305 and
//! AES-256-GCM, the 1 MiB plaintext limit and the 16-byte tag length.

pub(super) const ALGO_CHACHA20_POLY1305: u64 = 0;
pub(super) const ALGO_AES256_GCM: u64 = 1;
pub(super) const MAX_AEAD_PLAINTEXT: usize = 1024 * 1024;
pub(super) const TAG_LEN: usize = 16;
