// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What an assertion wants, by its kind, as run-spec-test.py reads it: the
//! values an assert_return names (the first one replaced of a NaN kind by its
//! NaN), a trap text, or anything for an action.

use crate::json::Json;
use crate::value::Typed;
use crate::verdict::Want;

/// What an assertion of `kind` wants; None for a kind the driver does not run.
pub(super) fn want(kind: &str, cmd: &Json) -> Option<Want> {
    Some(match kind {
        "action" => Want::Anything,
        "assert_return" => Want::Values(typed(cmd.get("expected").map(Json::items).unwrap_or(&[]))),
        "assert_return_canonical_nan" | "assert_return_arithmetic_nan" => {
            let mut v = typed(cmd.get("expected").map(Json::items).unwrap_or(&[]));
            if let Some(first) = v.first_mut() {
                first.1 =
                    if kind.contains("canonical") { "nan:canonical" } else { "nan:arithmetic" }
                        .into();
            }
            Want::Values(v)
        }
        "assert_trap" => Want::Trap(cmd.text("text").to_string()),
        "assert_exhaustion" => Want::Trap("stack overflow".into()),
        _ => return None,
    })
}

fn typed(values: &[Json]) -> Vec<Typed> {
    values.iter().map(|v| (v.text("type").to_string(), v.text("value").to_string())).collect()
}
