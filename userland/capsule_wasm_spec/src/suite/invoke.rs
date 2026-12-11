// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One invoke, as runInvoke: the blacklist first, then the call, judged and
//! logged.

use super::blacklist::{glob, SKIPPED};
use super::{skipped, Stats};
use crate::json::Json;
use crate::repl::Repl;
use crate::text::log_line;
use crate::value::{escape_field, format_value};
use crate::verdict::{judge, Want};

pub struct Call<'a> {
    pub source: &'a str,
    pub module: &'a str,
    pub action: &'a Json,
    pub want: &'a Want,
}

pub fn invoke(call: &Call, repl: &mut Repl, stats: &mut Stats, log: &mut dyn FnMut(String)) {
    let field = escape_field(call.action.text("field"));
    let args = call.action.get("args").map(Json::items).unwrap_or(&[]);
    let raw: Vec<String> = args.iter().map(|a| a.text("value").to_string()).collect();
    let shown: Vec<String> =
        args.iter().map(|a| format_value(a.text("value"), a.text("type"))).collect();
    let id = format!("{} {} {field}({})", call.source, call.module, raw.join(", "));
    if SKIPPED.iter().any(|p| glob(p, &id)) {
        skipped(stats, log, format!("{id} (blacklisted)"));
        return;
    }
    stats.run += 1;
    let answer = repl.invoke(&field, &raw);
    let judged = judge(answer.as_deref().map_err(|e| *e), call.want);
    if judged.2 {
        stats.ok += 1;
    }
    let shown = format!("{} {field}({})", call.module, shown.join(", "));
    log(log_line(call.source, &shown, &judged));
}
