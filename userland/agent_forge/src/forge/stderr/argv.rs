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

//! A program that reads an option as a value by its place in sys.argv.
//! A test ran `python3 -m csvsum semi.csv b --delimiter ;` and the program
//! took sys.argv[3], the word --delimiter, for the delimiter; told the line
//! it printed and the arguments, a small model still changed what it
//! printed, four attempts in a row (benchmark project 25-csv-sum). Where a
//! written line reads sys.argv at a place that, for the arguments the test
//! gave, holds an option, the line, the place and the option are named. The
//! files of the coder are read as text, never run.

use crate::tree::Change;

const RAN: &str = "CompletedProcess(args=[";

/// The sys.argv a run of Python saw, from the list of its arguments: after
/// `-m module` the module stands at place 0, else the script does.
fn argv(report: &str) -> Vec<Vec<String>> {
    let lists = report.split(RAN).skip(1).filter_map(|rest| rest.split_once("]").map(|r| r.0));
    let words = |list: &str| -> Vec<String> {
        list.split(", ").map(|w| w.trim_matches('\'').to_string()).collect()
    };
    let python = |w: &String| w.rsplit('/').next().is_some_and(|n| n.starts_with("python"));
    let run = |args: Vec<String>| -> Option<Vec<String>> {
        let first = args.iter().position(|w| !python(w))?;
        Some(match args[first].as_str() {
            "-m" => args.get(first + 1..)?.to_vec(),
            _ => args[first..].to_vec(),
        })
    };
    lists.map(words).filter_map(run).collect()
}

/// For each written line that reads sys.argv at a place holding an option
/// in a run the report shows, a sentence for the next attempt.
pub fn options(changes: &[Change], report: &str) -> String {
    let runs = argv(report);
    let mut out = String::new();
    for c in changes.iter().filter(|c| c.path.ends_with(".py")) {
        let Some(text) = c.after.as_deref().map(String::from_utf8_lossy) else { continue };
        for (k, line) in text.lines().enumerate() {
            for (_, rest) in
                line.match_indices("sys.argv[").map(|(at, m)| line.split_at(at + m.len()))
            {
                let Some(place) = rest.split_once(']').and_then(|(n, _)| n.parse::<usize>().ok())
                else {
                    continue;
                };
                for run in &runs {
                    let Some(word) = run.get(place).filter(|w| w.starts_with("--")) else {
                        continue;
                    };
                    let note = format!(
                        "\n{}, line {}, reads sys.argv[{place}] as a value: `{}`. The test ran it \
                         with the arguments {}, where sys.argv[{place}] is the option {word}, not \
                         a value. Read the arguments with argparse, which finds {word} before, \
                         between or after the values: parser.add_argument(\"{word}\") beside an \
                         add_argument for each value, then parser.parse_args().\n",
                        c.path,
                        k + 1,
                        line.trim(),
                        run[1..].join(" ")
                    );
                    if !out.contains(&note) {
                        out.push_str(&note);
                    }
                }
            }
        }
    }
    out
}
