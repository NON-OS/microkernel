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

// Package tally counts the words of a text.
package tally

import (
	"sort"
	"strings"
)

// Counts holds how often each word was seen.
type Counts map[string]int

// Entry is one word and how often it was seen.
type Entry struct {
	Word string
	N    int
}

// Count counts the words of text, which white space separates.
func Count(text string) Counts {
	c := Counts{}
	for _, w := range strings.Fields(text) {
		c[w]++
	}
	return c
}

// Total is how many words were counted.
func (c Counts) Total() int {
	n := 0
	for _, k := range c {
		n += k
	}
	return n
}

// Top answers the n most frequent words, the most frequent first and
// words seen equally often in the order of the alphabet.
func (c Counts) Top(n int) []Entry {
	all := make([]Entry, 0, len(c))
	for w, k := range c {
		all = append(all, Entry{w, k})
	}
	sort.Slice(all, func(i, j int) bool {
		if all[i].N != all[j].N {
			return all[i].N > all[j].N
		}
		return all[i].Word < all[j].Word
	})
	return all[:min(n, len(all))]
}
