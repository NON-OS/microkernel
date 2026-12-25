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

//! What Settings changed, kept on a machine that keeps state.
//!
//! The answers of Setup (setup_record) are what the person chose at first boot.
//! Everything changed afterwards in Settings lives in the policy store, which
//! is memory: on an installed machine a wallpaper chosen, a volume turned
//! down or a name corrected would come back as setup left it at every boot.
//! The policy service writes this record whenever a value changes on a
//! machine that keeps state, and puts it back after the answers at boot, so
//! a change made in Settings stays made.
//!
//! The record is `NSV1`, then one entry per kept field: its id (u16 LE), its
//! kind, the value length, the value. The first entry is the wallpaper
//! the era of the catalog (`era`), which no field has the id of. A record that does not frame whole is
//! refused whole; an entry for a field this build does not keep is skipped,
//! so a record from a later build still restores what this one knows. A later
//! build that changes the framing itself writes another digit after `NSV`,
//! and this one refuses the whole of it as `Refused::Newer`.

use alloc::vec::Vec;

use crate::field::Field;
use crate::field_decode::decode;
use crate::field_kind::kind_of;
use crate::kind::{KIND_BOOL, KIND_I8, KIND_STR, KIND_U64, KIND_U8};
use crate::limits::STR_MAX;

mod era;
mod keep_of;
mod refused;
mod value;

pub use keep_of::{keep_of, Keep};
pub use refused::Refused;
pub use value::Value;

pub const SETTINGS_DIR: &[u8] = b"/nonos/settings";
pub const VALUES_PATH: &[u8] = b"/nonos/settings/values";

const MAGIC: [u8; 4] = *b"NSV1";

/// The fields a person sets in Settings or setup and expects to stay set:
/// those `keep_of` answers `Kept` for, in the order the record has them.
/// Persistent is not among them: it is what decides whether any are kept.
pub const KEPT: &[Field] = &[
    Field::Username,
    Field::Hostname,
    Field::QwenTier,
    Field::Timezone,
    Field::ClockFormat24,
    Field::NotificationsEnabled,
    Field::WifiRadio,
    Field::Wallpaper,
    Field::WallpapersKept,
    Field::Theme,
    Field::HighContrast,
    Field::FontSize,
    Field::AnimationsEnabled,
    Field::DisplayLayout,
    Field::DisplayScale1,
    Field::DisplayScale2,
    Field::DisplayScale3,
    Field::DisplayScale4,
    Field::DisplayAccess1,
    Field::DisplayAccess2,
    Field::DisplayAccess3,
    Field::DisplayAccess4,
    Field::MouseSensitivity,
    Field::SoundEnabled,
    Field::Volume,
    Field::AlertSounds,
    Field::KernelPreempt,
    Field::NetworkRoute,
    Field::AppRoutes,
    Field::KeyboardLayout,
    Field::AppsOff,
    Field::AutoLockTimeout,
    Field::LockOnLid,
    Field::LockInhibitHolds,
    Field::BluetoothRadio,
];

/// The most a record can be, every kept field at its widest.
pub const VALUES_MAX: usize = 4 + era::ENTRY_LEN + KEPT.len() * (4 + STR_MAX);

/// The record for `values`. A value whose kind is not that of its field, or a
/// field not kept, is left out rather than written wrong.
pub fn encode<'a>(values: impl IntoIterator<Item = (Field, Value<'a>)>) -> Vec<u8> {
    let mut out = Vec::from(MAGIC);
    out.extend_from_slice(&era::ENTRY);
    for (field, value) in values {
        if !KEPT.contains(&field) || kind_of(field) != value.kind() {
            continue;
        }
        let (small, body): ([u8; 8], &[u8]);
        let len = match value {
            Value::Bool(b) => {
                small = [b as u8, 0, 0, 0, 0, 0, 0, 0];
                1
            }
            Value::U8(v) => {
                small = [v, 0, 0, 0, 0, 0, 0, 0];
                1
            }
            Value::I8(v) => {
                small = [v as u8, 0, 0, 0, 0, 0, 0, 0];
                1
            }
            Value::U64(v) => {
                small = v.to_le_bytes();
                8
            }
            Value::Str(s) if s.len() <= STR_MAX => {
                small = [0; 8];
                s.len()
            }
            Value::Str(_) => continue,
        };
        body = match value {
            Value::Str(s) => s,
            _ => &small[..len],
        };
        out.extend_from_slice(&(field as u32 as u16).to_le_bytes());
        out.push(value.kind());
        out.push(len as u8);
        out.extend_from_slice(body);
    }
    out
}

/// Every kept value in `raw`, or `None` when the record does not frame whole.
pub fn decode_values(raw: &[u8]) -> Option<Vec<(Field, Value<'_>)>> {
    let mut rest = raw.strip_prefix(&MAGIC)?;
    let this_era = era::is_this(rest);
    let mut out = Vec::new();
    while !rest.is_empty() {
        let head = rest.get(..4)?;
        let id = u16::from_le_bytes([head[0], head[1]]) as u32;
        let (kind, len) = (head[2], head[3] as usize);
        let body = rest.get(4..4 + len)?;
        rest = &rest[4 + len..];
        let keep = |f: &Field| {
            KEPT.contains(f) && kind_of(*f) == kind && (this_era || !era::names_a_picture(*f))
        };
        let Some(field) = decode(id).filter(keep) else {
            continue;
        };
        let value = match (kind, body) {
            (KIND_BOOL, [b]) => Value::Bool(*b != 0),
            (KIND_U8, [v]) => Value::U8(*v),
            (KIND_I8, [v]) => Value::I8(*v as i8),
            (KIND_U64, b) if b.len() == 8 => Value::U64(u64::from_le_bytes(b.try_into().ok()?)),
            (KIND_STR, s) if s.len() <= STR_MAX => Value::Str(s),
            _ => return None,
        };
        out.push((field, value));
    }
    Some(out)
}
