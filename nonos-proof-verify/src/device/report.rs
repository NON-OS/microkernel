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

//! Render device reports with stable exit codes and v1 envelope fields.

mod details;

use crate::cli::Output;
use crate::report::{q, shown, Verdict, FORMAT, FORMAT_VERSION};

use super::statement::Publics;

pub(super) enum Check {
    Verified,
    Failed(&'static str, u32, &'static str),
    Unreadable(String),
}

impl Check {
    fn verdict(&self) -> Verdict {
        match self {
            Self::Verified => Verdict::Verified,
            Self::Failed(..) => Verdict::Failed,
            Self::Unreadable(_) => Verdict::CouldNotCheck,
        }
    }

    fn detail(&self) -> (&str, Option<u32>, &str) {
        match self {
            Self::Verified => ("device-proof", None, "device STARK proof verified"),
            Self::Failed(stage, code, reason) => (stage, Some(*code), reason),
            Self::Unreadable(reason) => ("device-entry", None, reason),
        }
    }
}

pub(super) struct Entry {
    pub(super) path: String,
    pub(super) publics: Option<Publics>,
    pub(super) status: Check,
}

impl Entry {
    pub(super) fn unreadable(path: &str, reason: String) -> Self {
        Self { path: path.into(), publics: None, status: Check::Unreadable(reason) }
    }

    fn json(&self) -> String {
        let (stage, code, reason) = self.status.detail();
        let code = code.map_or_else(|| "null".into(), |code| code.to_string());
        let device = self.publics.as_ref().map_or_else(|| "null".into(), details::json);
        let proof = if matches!(self.status, Check::Verified) { "\"stark\"" } else { "null" };
        format!(
            "{{\"entry\":{},\"trailer\":{},\"kind\":\"device\",\"slot\":null,\"verdict\":{},\
             \"stage\":{},\"code\":{code},\"reason\":{},\"proof\":{proof},\"device\":{device}}}",
            q(&self.path),
            q(&self.path),
            q(self.status.verdict().name()),
            q(stage),
            q(reason)
        )
    }

    fn text(&self) -> String {
        let (_, _, reason) = self.status.detail();
        let mut line =
            format!("{} {}: {}\n", self.status.verdict().name(), shown(&self.path), shown(reason));
        if let Some(publics) = &self.publics {
            line.push_str(&details::text(publics));
        }
        line
    }
}

pub(super) fn render(json: bool, entries: &[Entry], refusal: Option<String>) -> Output {
    let verdict = if entries.iter().any(|entry| entry.status.verdict() == Verdict::Failed) {
        Verdict::Failed
    } else if entries.is_empty()
        || entries.iter().any(|entry| entry.status.verdict() == Verdict::CouldNotCheck)
    {
        Verdict::CouldNotCheck
    } else {
        Verdict::Verified
    };
    let code = verdict.exit_code();
    let mut stderr = String::new();
    if let Some(reason) = refusal.as_deref() {
        stderr = format!("nonos-proof-verify: {}\n", shown(reason));
    }
    let stdout = if json {
        let refusal = refusal.as_deref().map_or_else(|| "null".into(), q);
        let results = entries.iter().map(Entry::json).collect::<Vec<_>>().join(",");
        format!(
            "{{\"format\":{},\"version\":{FORMAT_VERSION},\"tool_version\":{},\"verdict\":{},\
             \"mode\":\"device\",\"exit_code\":{code},\"release\":false,\"root\":null,\
             \"transcript\":null,\"refusal\":{refusal},\"results\":[{results}]}}\n",
            q(FORMAT),
            q(env!("CARGO_PKG_VERSION")),
            q(verdict.name())
        )
    } else {
        let mut out: String = entries.iter().map(Entry::text).collect();
        if let Some(reason) = refusal {
            out.push_str(&format!("{}\n", shown(&reason)));
        }
        out.push_str(&format!("verdict: {}\n", verdict.name()));
        out
    };
    Output { code, stdout, stderr }
}
