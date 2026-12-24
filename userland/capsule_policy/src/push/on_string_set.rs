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

use nonos_policy_proto::Field;

use super::kernel_field::{DOMAIN_NAME, HOSTNAME, KIND_STR};
use super::raw;

/// Tells the kernel of the host or domain name: false when it refused
/// `value`, true when it took it or `field` is not one it is told of.
pub fn on_string_set(field: Field, value: &[u8]) -> bool {
    let field_id = match field {
        Field::Hostname => HOSTNAME,
        Field::DomainName => DOMAIN_NAME,
        _ => return true,
    };
    raw::took(field_id, KIND_STR, value)
}
