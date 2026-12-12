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

//! What became of the files an answer wrote, and what the next attempt is
//! told of each that did not land: a file outside the folders of the task,
//! a sealed test, an edit whose lines are not in the file, an edit that
//! asks for the lines the file already has, an edit with no hunk, and a
//! hunk that searches for the lines of a sealed test.

#[derive(Default)]
pub struct Applied {
    /// Every path refused, a sealed test among them.
    pub refused: Vec<String>,
    /// The refused paths that are sealed tests.
    pub sealed: Vec<String>,
    pub missed: Vec<(String, usize)>,
    /// (edit path, sealed test path) of each missed hunk whose search lines
    /// are lines of that sealed test.
    pub of_seal: Vec<(String, String)>,
    /// Edits whose REPLACE lines are their SEARCH lines.
    pub same: Vec<String>,
    /// Edits of files there whose blocks hold no hunk of either form.
    pub hunkless: Vec<String>,
}

impl Applied {
    /// Hunk `k` of the edit of `path` missed; when every line it searched
    /// for is a line of a sealed test, that test is kept with it.
    pub fn miss(&mut self, path: String, k: usize, search: &str, sealed: &[(String, String)]) {
        let lines: Vec<&str> = search.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let held = |text: &String| lines.iter().all(|l| text.lines().any(|t| t.trim() == *l));
        let seal = sealed.iter().find(|(_, text)| !lines.is_empty() && held(text));
        if let Some((seal, _)) = seal {
            let pair = (path.clone(), seal.clone());
            if !self.of_seal.contains(&pair) {
                self.of_seal.push(pair);
            }
        }
        self.missed.push((path, k));
    }

    /// What the coder is told of the files it may not write.
    pub fn outside(&self) -> String {
        let mut out = String::new();
        if !self.sealed.is_empty() {
            out.push_str(&format!(
                "The sealed tests are fixed and were not changed: {}. Change your own files \
                 until the tests pass as they are.\n",
                self.sealed.join(", ")
            ));
        }
        let other: Vec<&str> =
            self.refused.iter().filter(|p| !self.sealed.contains(p)).map(String::as_str).collect();
        if !other.is_empty() {
            out.push_str(&format!(
                "These files were outside the folders of this task and were not written: {}. \
                 Write only in your folders; another task writes the rest.\n",
                other.join(", ")
            ));
        }
        out
    }

    /// What the coder is told of its edits that changed nothing.
    pub fn told(&self) -> String {
        let mut out = String::new();
        if !self.same.is_empty() {
            out.push_str(&format!(
                "These EDIT blocks changed nothing, since their REPLACE lines are their SEARCH \
                 lines: {}. Put in REPLACE the lines as they should be after the fix.\n",
                self.same.join(", ")
            ));
        }
        if !self.hunkless.is_empty() {
            out.push_str(&format!(
                "These EDIT blocks held no hunk and changed nothing: {}. Write each hunk as \
                 <<<<<<< SEARCH, the lines as they are, =======, the lines as they should be, \
                 >>>>>>> REPLACE, or write the whole file with FILE:.\n",
                self.hunkless.join(", ")
            ));
        }
        for (path, seal) in &self.of_seal {
            out.push_str(&format!(
                "An EDIT hunk of {path} searches for lines of the sealed test {seal}, which are \
                 not in {path}. The sealed test is fixed: change {path} so that the test passes \
                 as it is written.\n"
            ));
        }
        if !self.missed.is_empty() {
            let each: Vec<String> =
                self.missed.iter().map(|(p, k)| format!("{p} (hunk {})", k + 1)).collect();
            out.push_str(&format!(
                "These EDIT hunks did not apply, and their files are as they were: {}. The SEARCH \
                 lines of a hunk must be copied exactly from the file as it is, and occur in it \
                 once; add lines round them to make them unique, or write the whole file with \
                 FILE:.\n",
                each.join(", ")
            ));
        }
        out
    }
}
