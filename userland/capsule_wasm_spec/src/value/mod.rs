// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Values as the run-spec-test.py of wasm3 writes and compares them in its default
//! "fp" format: a float by its value to 6 (f32) or 10 (f64) places with the
//! trailing zeros dropped, in the exponent form of Python when that is too long,
//! any NaN as "nan:any"; an integer as its text. Expected and actual go
//! through the same text, so the comparison is as loose as that of the driver.

/// One value: its type ("i32", "f64", ...) and its bits as decimal text.
pub type Typed = (String, String);

/// A field name as the driver sends it: as it is when every character is
/// printable ASCII other than space and backslash, else each UTF-8 byte as
/// \xNN, and the empty name as \x00.
pub fn escape_field(s: &str) -> String {
    if s.is_empty() {
        return "\\x00".into();
    }
    if s.bytes().all(|b| (0x21..0x7f).contains(&b) && b != b'\\') {
        return s.into();
    }
    s.bytes().map(|b| format!("\\x{b:02x}")).collect()
}

pub(super) fn as_float(raw: &str, ty: &str) -> Option<f64> {
    let bits: u64 = raw.parse().ok()?;
    match ty {
        "f32" => Some(f32::from_bits(u32::try_from(bits).ok()?) as f64),
        "f64" => Some(f64::from_bits(bits)),
        _ => None,
    }
}

/// formatValueFloat for a float, the text itself for anything else.
pub fn format_value(raw: &str, ty: &str) -> String {
    let places = match ty {
        "f32" => 6,
        "f64" => 10,
        _ => return raw.into(),
    };
    let Some(x) = as_float(raw, ty) else {
        return raw.into();
    };
    if x.is_nan() {
        return "nan".into();
    }
    let mut out = format!("{x:.places$}").trim_end_matches('0').to_string();
    if out.ends_with('.') {
        out.push('0');
    }
    if out.len() > places * 2 {
        out = python_exp(x, places);
    }
    out
}

/// "{:.Ne}" as Python writes it: the exponent signed and of two digits at least.
fn python_exp(x: f64, places: usize) -> String {
    let rust = format!("{x:.places$e}");
    let Some((mantissa, exp)) = rust.split_once('e') else {
        return rust;
    };
    let e: i32 = exp.parse().unwrap_or(0);
    let sign = if e < 0 { '-' } else { '+' };
    format!("{mantissa}e{sign}{:02}", e.unsigned_abs())
}

mod list;
pub use list::{combine, normalize, parse_results};
