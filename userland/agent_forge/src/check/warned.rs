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

//! The warnings pytest prints for a failed run, moved ahead of its
//! failures. pytest writes them after the failures, so the end of the
//! output a model is told holds them and not the failure: benchmark
//! project 47-calc-rpc, attempt six of a run, three tracebacks of a server
//! thread filled what was kept, and "DID NOT RAISE RPCError" was cut away.

/// The line pytest ends its warnings with.
const DOCS: &str = "-- Docs: https://docs.pytest.org";

/// `output` with its pytest warnings section first; as it was when it has
/// none.
pub fn warned(output: &str) -> String {
    let lines: Vec<&str> = output.lines().collect();
    let start = lines.iter().position(|l| l.contains(" warnings summary "));
    let Some(start) = start else { return output.to_string() };
    let Some(end) = lines[start..].iter().position(|l| l.starts_with(DOCS)) else {
        return output.to_string();
    };
    let end = start + end + 1;
    let order = [&lines[start..end], &lines[..start], &lines[end..]];
    order.iter().flat_map(|part| part.iter()).map(|l| format!("{l}\n")).collect()
}
