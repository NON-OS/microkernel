// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A list of values as run-spec-test.py turns one into text and back:
//! normalizeResults, combineResults and parseResults.

use super::{as_float, format_value, Typed};

/// normalizeResults: each value as text, a NaN of either kind as "nan:any".
pub fn normalize(values: &[Typed]) -> Vec<Typed> {
    values
        .iter()
        .map(|(ty, raw)| {
            let float = ty == "f32" || ty == "f64";
            let nan = raw == "nan:canonical"
                || raw == "nan:arithmetic"
                || as_float(raw, ty).is_some_and(f64::is_nan);
            let text = if float && nan { "nan:any".into() } else { format_value(raw, ty) };
            (ty.clone(), text)
        })
        .collect()
}

/// combineResults: "value:type, value:type".
pub fn combine(values: &[Typed]) -> String {
    values.iter().map(|(ty, v)| format!("{v}:{ty}")).collect::<Vec<_>>().join(", ")
}

/// parseResults over wasm3 "Result: 1:i32, 2:i64": None where the driver
/// itself would stop on the text (a value with no type, or not a number).
pub fn parse_results(s: &str) -> Option<Vec<Typed>> {
    s.split(", ")
        .map(|v| {
            let mut parts = v.split(':');
            let n: i128 = parts.next()?.trim().parse().ok()?;
            Some((parts.next()?.to_string(), n.to_string()))
        })
        .collect()
}
