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

use super::ROOT;

/// Every place in the kernel that publishes a process token, and so sets
/// what it holds. Each is bounded: the spawn install through the profile gate,
/// the reissue (grant, revoke, a thread joining its group) through the
/// envelope or by only removing, the rebind by republishing the bits already
/// held. A sixth writer fails here until it is reviewed.
#[test]
fn a_token_is_published_from_three_places_only() {
    let mut sites = Vec::new();
    let mut stack = vec![std::path::PathBuf::from(format!("{ROOT}/src"))];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap() {
            let path = e.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let src = std::fs::read_to_string(&path).unwrap();
                for line in src.lines() {
                    let named =
                        line.contains("authority::publish") && !line.trim_start().starts_with("//");
                    if (line.contains("publish(&") && line.contains("cells")) || named {
                        let rel =
                            path.strip_prefix(format!("{ROOT}/")).unwrap().display().to_string();
                        sites.push(format!("{rel}:{}", line.trim()));
                    }
                }
            }
        }
    }
    sites.sort();
    assert_eq!(
        sites,
        [
            // install_spawn, inside the install-once compare_exchange map.
            "src/process/caps/calls.rs:publish(&pcb.authority_cells(), fresh);",
            // rebind_address_space.
            "src/process/caps/calls.rs:publish(&pcb.authority_cells(), fresh);",
            "src/process/caps/calls.rs:use super::authority::publish;",
            "src/process/caps/reissue.rs:(Fate::Publish, Some(token)) => publish(&m.cells, token),",
        ]
    );
}
