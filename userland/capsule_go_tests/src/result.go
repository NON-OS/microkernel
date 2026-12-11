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

package main

import "strings"

// result emits the record of one "--- PASS|FAIL|SKIP: name (secs)" line.
func (p *parser) result(trimmed string) {
	name := trimmed[10:]
	if i := strings.LastIndex(name, " ("); i >= 0 {
		name = name[:i]
	}
	switch trimmed[4:8] {
	case "PASS":
		emit("GOTEST %s PASS %s", p.path, name)
	case "FAIL":
		p.s.failed++
		emit("GOTEST %s FAIL %s", p.path, name)
		lines := p.pending[name]
		if len(lines) > outKeep {
			lines = lines[len(lines)-outKeep:]
		}
		for _, l := range lines {
			emit("GOTEST-OUT %s %s", p.path, l)
		}
		p.after, p.afterLines = name, 0
	case "SKIP":
		// the message of t.Skip comes before the result, as the test last
		// output line.
		if why := lastLine(p.pending[name]); why != "" {
			emit("GOTEST %s SKIP %s %s", p.path, name, why)
		} else {
			p.skipped = name
		}
	}
	delete(p.pending, name)
}
