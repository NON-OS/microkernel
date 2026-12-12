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

//! One line of results per project, and the summary: the autonomy rate, the
//! share of projects that shipped with every sealed test green and no help,
//! overall and by tier, and the finished projects per hour of wall time.

use serde_json::{json, Value};

use crate::engine::Spent;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub tier: u8,
    pub shipped: bool,
    /// Sealed tests passing on the shipped package, graded on their own.
    pub passed: usize,
    pub sealed: usize,
    pub tasks: usize,
    pub merged: usize,
    pub planned: bool,
    pub tokens: u64,
    pub wall_s: u64,
    /// Why the run stopped short, when the forge itself failed.
    pub error: Option<String>,
    /// What Tide spent on the project; nothing when another engine served it.
    pub spent: Spent,
}

impl Entry {
    /// Shipped, and every sealed test passes on what shipped.
    pub fn autonomous(&self) -> bool {
        self.shipped && self.passed == self.sealed && self.error.is_none()
    }

    /// An entry as `json` wrote it.
    pub fn from_json(v: &Value) -> Option<Entry> {
        Some(Entry {
            name: v["project"].as_str()?.into(),
            tier: v["tier"].as_u64()? as u8,
            shipped: v["shipped"].as_bool()?,
            passed: v["sealed_passed"].as_u64()? as usize,
            sealed: v["sealed"].as_u64()? as usize,
            tasks: v["tasks"].as_u64()? as usize,
            merged: v["merged"].as_u64()? as usize,
            planned: v["planned"].as_bool()?,
            tokens: v["tokens"].as_u64()?,
            wall_s: v["wall_s"].as_u64()?,
            error: v["error"].as_str().map(String::from),
            spent: Spent::from_json(&v["spent"]).unwrap_or_default(),
        })
    }

    pub fn json(&self) -> Value {
        json!({
            "project": self.name, "tier": self.tier, "autonomous": self.autonomous(),
            "shipped": self.shipped, "sealed_passed": self.passed, "sealed": self.sealed,
            "tasks": self.tasks, "merged": self.merged, "planned": self.planned,
            "tokens": self.tokens, "wall_s": self.wall_s, "error": self.error,
            "spent": self.spent.json(),
        })
    }
}

/// The summary of a run of the benchmark, as JSON and as text.
pub fn summary(entries: &[Entry], engine: &str) -> (Value, String) {
    let rate = |es: &[&Entry]| (es.iter().filter(|e| e.autonomous()).count(), es.len());
    let all: Vec<&Entry> = entries.iter().collect();
    let (ok, n) = rate(&all);
    let mut text = format!("autonomy rate {ok}/{n} ({:.1}%) on {engine}\n", pct(ok, n));
    let mut tiers = Vec::new();
    for t in 1..=5u8 {
        let es: Vec<&Entry> = entries.iter().filter(|e| e.tier == t).collect();
        let (k, m) = rate(&es);
        if m > 0 {
            text.push_str(&format!("  tier {t}: {k}/{m}\n"));
            tiers.push(json!({"tier": t, "autonomous": k, "projects": m}));
        }
    }
    let tokens: u64 = entries.iter().map(|e| e.tokens).sum();
    let planned = entries.iter().filter(|e| e.planned).count();
    // Tokens per finished project: what one merged change costs, every
    // attempt and every task of the project counted (T19).
    let per = tokens.checked_div(ok as u64);
    let each = per.map_or(String::from("none finished"), |p| format!("{p} per finished project"));
    text.push_str(&format!(
        "  planner's own plan used in {planned}/{n}; {tokens} tokens in all, {each}\n"
    ));
    // Finished projects per hour of the wall time of the whole run, every
    // the time of the project counted, the ones that did not finish among them (C2).
    let wall: u64 = entries.iter().map(|e| e.wall_s).sum();
    let hourly = (wall > 0).then(|| ok as f64 * 3600.0 / wall as f64);
    text.push_str(&match hourly {
        Some(h) => format!("  {ok} finished in {wall} s of wall time, {h:.2} per hour\n"),
        None => String::from("  no wall time recorded\n"),
    });
    let spent = entries.iter().fold(Spent::default(), |s, e| s.plus(e.spent));
    if spent.input > 0 {
        text.push_str(&spent.line());
    }
    let v = json!({"spent": spent.json(), "engine": engine, "autonomous": ok, "projects": n, "rate": pct(ok, n), "tiers": tiers, "tokens": tokens, "tokens_per_finished": per, "wall_s": wall, "finished_per_hour": hourly});
    (v, text)
}

fn pct(k: usize, n: usize) -> f64 {
    if n == 0 {
        0.0
    } else {
        100.0 * k as f64 / n as f64
    }
}
