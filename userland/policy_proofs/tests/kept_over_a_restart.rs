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

//! What Settings changed, over a restart: the real store, snapshot, keeper
//! loop and restore, with the disk between two boots a record in memory.

use std::sync::{Mutex, MutexGuard};

use nonos_libc::{set_uptime_ms, take_said};
use nonos_policy_proto::display_access::{DisplayAccess, ACCESS_FIELDS, FILTERS, MAG_STEPS};
use nonos_policy_proto::displays::{SCALES, SCALE_FIELDS};
use nonos_policy_proto::settings_record::{encode, Value, KEPT};
use nonos_policy_proto::setup_record::{Answers, Host, Name, Record, Tier};
use nonos_policy_proto::{decode_field, kind_of, max_of, route, wallpapers_kept, Field};
use nonos_policy_proto::{KIND_BOOL, KIND_I8, KIND_STR, KIND_U64, KIND_U8};
use policy_proofs::keep::{on_disk, tick};
use policy_proofs::restore::{put_back, put_back_answers, set_settled};
use policy_proofs::store::{defaults, get_bool, get_i8, get_str, get_u64, get_u8, state::STORE};
use policy_proofs::store::{set_bool, set_i8, set_str, set_u64, set_u8, STRING_CAP};

/// The store is one for the process, so one test at a time has it, at boot.
fn boot() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    let held = ONE.lock().unwrap_or_else(|e| e.into_inner());
    restart();
    held
}

fn restart() {
    *STORE.lock() = defaults::store();
    set_settled(true);
    let _ = take_said();
}

/// Every value of the store, by field id, but for what it says of the record.
fn all() -> Vec<(u32, String)> {
    let mut text = [0u8; STRING_CAP];
    (0..=0xFFFF)
        .filter_map(decode_field)
        .filter(|&f| f != Field::KeptRefused)
        .map(|f| {
            let v = match kind_of(f) {
                KIND_BOOL => format!("{:?}", get_bool::get(f)),
                KIND_U8 => format!("{:?}", get_u8::get(f)),
                KIND_I8 => format!("{:?}", get_i8::get(f)),
                KIND_U64 => format!("{:?}", get_u64::get(f)),
                _ => format!("{:?}", get_str::get(f, &mut text).map(|n| text[..n].to_vec())),
            };
            (f as u32, v)
        })
        .collect()
}

/// Set `field` to a value that is not the one it has.
fn change(field: Field) -> bool {
    match kind_of(field) {
        KIND_BOOL => set_bool::set(field, !get_bool::get(field).expect("a switch")),
        KIND_I8 => set_i8::set(field, -5),
        KIND_STR => set_str::set(field, b"ada"),
        KIND_U64 if field == Field::WallpapersKept => {
            set_u64::set(field, wallpapers_kept::ALL >> 1)
        }
        KIND_U64 => set_u64::set(field, 0b10_01),
        KIND_U8 if SCALE_FIELDS.contains(&field) => set_u8::set(field, 6),
        KIND_U8 => {
            let was = get_u8::get(field).expect("a number");
            set_u8::set(field, if was == max_of(field).max(1) { 0 } else { was + 1 })
        }
        _ => false,
    }
}

/// The keeper loop, until what changed has been quiet long enough.
fn keeper_runs() {
    for ms in [10_000, 10_500, 11_500, 20_000] {
        set_uptime_ms(ms);
        tick();
    }
}

#[test]
fn what_settings_changed_is_there_after_a_restart() {
    let _boot = boot();
    assert!(set_bool::set(Field::Persistent, true));
    let before = all();
    for &f in KEPT {
        assert!(change(f), "{:#x} takes no other value", f as u32);
    }
    let after = all();
    for (was, now) in before.iter().zip(&after) {
        let kept = KEPT.iter().any(|&f| f as u32 == now.0);
        assert_eq!(was != now, kept, "{:#x}", now.0);
    }
    keeper_runs();
    let disk = on_disk().expect("a record");
    restart();
    put_back(&disk);
    assert!(set_bool::set(Field::Persistent, true));
    assert_eq!(all(), after);
}

#[test]
fn a_machine_that_keeps_nothing_writes_nothing() {
    let _boot = boot();
    for &f in KEPT {
        assert!(change(f));
    }
    keeper_runs();
    assert_eq!(on_disk(), None);
}

#[test]
fn nothing_is_written_before_the_restore_is_done() {
    let _boot = boot();
    set_settled(false);
    assert!(set_bool::set(Field::Persistent, true) && change(Field::Theme));
    keeper_runs();
    assert_eq!(on_disk(), None, "the defaults would replace what an earlier boot kept");
}

#[test]
fn a_record_of_an_earlier_build_leaves_the_rest_at_the_default() {
    let _boot = boot();
    put_back(&encode([
        (Field::Volume, Value::U8(9)),
        (Field::NetworkRoute, Value::U8(route::TOR)),
    ]));
    assert_eq!(get_u8::get(Field::Volume), Some(9));
    assert_eq!(get_u8::get(Field::NetworkRoute), Some(route::TOR));
    assert_eq!(get_u8::get(Field::FontSize), Some(defaults::store().font_size));
}

#[test]
fn a_record_that_cannot_be_read_gives_the_defaults_and_says_why() {
    let _boot = boot();
    let defaults = all();
    let whole = encode([(Field::Theme, Value::U8(1)), (Field::Username, Value::Str(b"ada"))]);
    let mut newer = whole.clone();
    newer[3] = b'2';
    let long = [&whole[..], &[0; 4096]].concat();
    for (raw, why) in [
        (&newer[..], "a later version wrote them"),
        (&whole[..whole.len() - 1], "not one whole record"),
        (&long, "not one whole record"),
        (&[], "not one whole record"),
        (b"NSV0", "not one whole record"),
        (&[0xFF; 64], "not one whole record"),
    ] {
        put_back(raw);
        assert_eq!(all(), defaults, "{why}");
        assert_eq!(get_bool::get(Field::KeptRefused), Some(true), "{why}");
        let said = String::from_utf8(take_said().concat()).expect("words");
        assert_eq!(
            said,
            format!("[POLICY] kept settings refused: {why}; the answers of setup and the defaults stand\n")
        );
    }
}

/// Settings says it until something is changed, which is when a new record
/// takes the place of the one refused. No program can say it, or take it back.
#[test]
fn a_refused_record_is_said_until_the_first_change() {
    let _boot = boot();
    assert!(set_bool::set(Field::Persistent, true));
    put_back(&encode([(Field::Volume, Value::U8(9))]));
    assert_eq!(get_bool::get(Field::KeptRefused), Some(false), "a record that was read");
    put_back(b"NSV2 of a later version");
    for v in [false, true] {
        assert!(!set_bool::set(Field::KeptRefused, v));
        assert!(!set_u8::set(Field::Volume, 101), "a value refused is no change");
        assert_eq!(get_bool::get(Field::KeptRefused), Some(true));
    }
    assert!(set_u8::set(Field::Volume, 12));
    assert_eq!(get_bool::get(Field::KeptRefused), Some(false));
    keeper_runs();
    put_back(&on_disk().expect("a new record"));
    assert_eq!(get_u8::get(Field::Volume), Some(12));
    assert_eq!(get_bool::get(Field::KeptRefused), Some(false));
}

#[test]
fn what_settings_changed_comes_after_the_answers_of_setup() {
    let _boot = boot();
    let answers = Answers {
        keyboard_layout: 2,
        timezone: -5,
        wallpaper: 3,
        username: Name::new(b"ada").expect("a name"),
        qwen_tier: Tier::EMPTY,
    };
    let setup = Record {
        answers,
        apps_off: 0,
        hostname: Host::EMPTY,
        route: route::TOR,
        wallpapers_kept: wallpapers_kept::ALL,
    }
    .encode();
    put_back_answers(&setup);
    let answered = all();
    assert_eq!(get_i8::get(Field::Timezone), Some(-5));
    put_back(b"NSV1 cut short");
    assert_eq!(all(), answered, "a damaged record takes no answer of setup away");
    put_back(&encode([(Field::Timezone, Value::I8(3))]));
    assert_eq!(get_i8::get(Field::Timezone), Some(3));
    assert_eq!(get_u8::get(Field::NetworkRoute), Some(route::TOR));
}

#[test]
fn a_value_the_store_would_refuse_leaves_that_field_alone() {
    let _boot = boot();
    put_back(&encode([
        (Field::FontSize, Value::U8(200)),
        (Field::HighContrast, Value::Bool(true)),
    ]));
    assert_eq!(get_u8::get(Field::FontSize), Some(defaults::store().font_size));
    assert_eq!(get_bool::get(Field::HighContrast), Some(true));
}

#[test]
fn a_display_holds_only_a_scale_the_compositor_takes() {
    let _boot = boot();
    for f in SCALE_FIELDS {
        for v in 0..=u8::MAX {
            assert_eq!(set_u8::set(f, v), SCALES.contains(&v), "{:#x} = {v}", f as u32);
        }
        assert_eq!(get_u8::get(f), Some(16));
    }
    assert!(set_u8::set(Field::DisplayLayout, 1) && !set_u8::set(Field::DisplayLayout, 2));
    for (i, f) in SCALE_FIELDS.into_iter().enumerate() {
        assert!(set_u8::set(f, SCALES[i + 1]));
    }
    assert_eq!(SCALE_FIELDS.map(|f| get_u8::get(f).expect("a scale")), [4, 5, 6, 8]);
}

#[test]
fn a_display_holds_only_an_accessibility_the_compositor_takes() {
    let _boot = boot();
    let mut held = 0;
    for v in 0..=u8::MAX {
        let ok = DisplayAccess::unpack(v).is_some_and(|a| a.pack() == Some(v));
        for f in ACCESS_FIELDS {
            assert_eq!(set_u8::set(f, v), ok, "{:#x} = {v}", f as u32);
        }
        held += usize::from(ok);
    }
    assert_eq!(held, FILTERS as usize * 2 * MAG_STEPS.len() * 2, "every choice has its byte");
    for (i, f) in ACCESS_FIELDS.into_iter().enumerate() {
        assert!(set_u8::set(f, i as u8 + 1));
    }
    assert_eq!(ACCESS_FIELDS.map(|f| get_u8::get(f).expect("a byte")), [1, 2, 3, 4]);
}
