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

use super::types::Output;
use crate::term::util::wrap_words;

impl<'a> Output<'a> {
    /// A row whose sentence starts at character `at`. On the screen it
    /// breaks between words to fit; in a pipe or a file the row is the one
    /// line it is.
    pub fn writeln_words(&mut self, line: &[u8], at: usize) {
        if self.sb.capturing() {
            return self.writeln(line);
        }
        let cols = self.sb.vt.cols();
        wrap_words(line, at, cols).iter().for_each(|l| self.writeln(l));
    }
}
