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

//! Putting back what Settings changed after setup (settings_record).

use nonos_policy_proto::kept_values::kept_values;
use nonos_policy_proto::settings_record::{Refused, Value};

use crate::push::settle;
use crate::store::state::kept_refused;
use crate::store::{set_u64, set_u8};

pub(super) fn apply(raw: &[u8]) {
    let values = match kept_values(raw) {
        Ok(values) => values,
        Err(why) => return refused(why),
    };
    // Each value goes through the setter Settings' own change went through,
    // so one the store would refuse now is refused here too. A field set
    // since this boot began keeps what it was set to.
    for (field, value) in values {
        if super::chosen::kept_back(field) {
            continue;
        }
        match value {
            // A value the kernel refuses is said on serial and undone.
            Value::Bool(v) => {
                let _ = settle::bool_value(field, v);
            }
            Value::I8(v) => {
                let _ = settle::i8_value(field, v);
            }
            Value::Str(v) => {
                let _ = settle::str_value(field, v);
            }
            Value::U8(v) => {
                let _ = set_u8::set(field, v);
            }
            Value::U64(v) => {
                let _ = set_u64::set(field, v);
            }
        }
    }
    super::apply::say(b"[POLICY] restored what Settings kept on an earlier boot\n");
}

/// Nothing of the record is applied, and the boot goes on. Settings asks for
/// `KeptRefused` and says it; the reason is in the boot log alone.
fn refused(why: Refused) {
    kept_refused();
    super::apply::say(b"[POLICY] kept settings refused: ");
    super::apply::say(why.name().as_bytes());
    super::apply::say(b"; the answers of setup and the defaults stand\n");
}
