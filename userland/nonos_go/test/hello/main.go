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

// The program the go-build check builds on NONOS and then runs: a module
// of two packages that needs nothing from a network. It counts the words
// of a fixed text and prints the most frequent, so its output is the same
// on every run.
package main

import (
	"fmt"
	"os"
	"runtime"

	"nonos.test/hello/tally"
)

const text = `the store keeps the files and the kernel keeps the keys
a program asks the kernel and the kernel asks the person`

func main() {
	counts := tally.Count(text)
	fmt.Printf("hello: %s on %s\n", runtime.Version(), runtime.GOOS)
	fmt.Printf("hello: %d words, %d distinct\n", counts.Total(), len(counts))
	for _, e := range counts.Top(3) {
		fmt.Printf("hello: %d %s\n", e.N, e.Word)
	}
	if counts.Total() != 22 {
		fmt.Println("hello: FAIL")
		os.Exit(1)
	}
	fmt.Println("hello: ok")
}
