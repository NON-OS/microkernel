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

//! An object without evidence only when asked for, and never both.

use super::flags;

fn args(extra: &[&str]) -> Vec<String> {
    let base = ["--stage-raw", "r", "--stage-elf", "e", "--kernel", "k", "--ed25519-pub", "p"];
    let more = ["--mldsa65-pub", "m", "--attest-root", "a", "--floor", "0", "--output", "o"];
    base.iter().chain(more.iter()).chain(extra).map(|s| s.to_string()).collect()
}

#[test]
fn evidence_is_required_unless_refused_by_name() {
    assert!(flags(&args(&[])).unwrap_err().contains("--no-evidence"));
    assert_eq!(flags(&args(&["--no-evidence"])).unwrap().1, None);
    let both = flags(&args(&["--stage-trailer", "t", "--boot-record", "b"])).unwrap();
    assert_eq!(both.1, Some(("t".into(), "b".into())));
}

#[test]
fn half_the_evidence_or_evidence_and_no_evidence_is_refused() {
    assert!(flags(&args(&["--stage-trailer", "t"])).is_err());
    let all = ["--no-evidence", "--stage-trailer", "t", "--boot-record", "b"];
    assert!(flags(&args(&all)).is_err());
}
