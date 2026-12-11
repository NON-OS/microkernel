// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Text as run-spec-test.py reads and writes it: the answer of the wasm read with
//! re.findall over MULTILINE text, and the spec-test.log line written.

/// Every capture of `prefix` .. `end` (or the end of the line) in `text`, a
/// line at a time, as the re.findall of Python reads it with MULTILINE.
pub fn captures<'a>(text: &'a str, prefix: &str, end: Option<&str>) -> Vec<&'a str> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        let mut from = 0;
        while let Some(i) = line[from..].find(prefix) {
            let start = from + i + prefix.len();
            let stop = match end {
                Some(e) => line[start..].find(e).map(|j| start + j),
                None => Some(line.len()),
            };
            match stop {
                Some(stop) => {
                    out.push(&line[start..stop]);
                    from = stop + end.map_or(0, str::len);
                }
                None => from = from + i + 1,
            }
            if from > line.len() {
                break;
            }
        }
    }
    out
}

/// The spec-test.log line: "source\t|\tmodule field(args)\t=>\t\tOK: ..." or
/// "FAIL: actual, should be: expected".
pub fn log_line(source: &str, call: &str, judged: &(String, String, bool)) -> String {
    let (actual, expect, passed) = judged;
    match passed {
        true => format!("{source}\t|\t{call}\t=>\t\tOK: {actual}"),
        false => format!("{source}\t|\t{call}\t=>\t\tFAIL: {actual}, should be: {expect}"),
    }
}
