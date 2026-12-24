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

use super::digest::{Digest, Hash};

/// The Finished verify_data for `secret`, given the transcript hash it covers.
pub fn finished_value(hash: Hash, secret: &[u8], th: &[u8]) -> Option<Digest> {
    let key = super::finished_key::finished_key(hash, secret)?;
    super::hmac::tag(hash, &key, &[th])
}
