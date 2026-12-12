// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"fmt"
	"os"
)

const (
	cPass = iota
	cFail
	cCrash
)

// place is the place file of a run: the package it is at, its state (r:
// begun, n: next to begin, d: the run is done) and the counts before it.
// A package begun and not ended is reported a CRASH by the next resume.
type place struct {
	at, done string
	counts   [3]int
}

func (p *place) mark(i int, state byte) {
	line := fmt.Sprintf("%6d %c %6d %6d %6d\n", i, state, p.counts[cPass], p.counts[cFail], p.counts[cCrash])
	if err := os.WriteFile(p.at, []byte(line), 0o644); err != nil {
		record("MARK %d %c not written: %v", i, state, err)
	}
}

// resume answers where to start and whether this is the first round: no
// place file, or one that does not read, starts the run from its first
// package.
func (p *place) resume() (from int, first bool) {
	data, err := os.ReadFile(p.at)
	if err != nil {
		return 0, true
	}
	var at int
	var state byte
	var c [3]int
	n, err := fmt.Sscanf(string(data), "%d %c %d %d %d", &at, &state, &c[0], &c[1], &c[2])
	if err != nil || n != 5 || at < 0 || at > len(packages) {
		return 0, true
	}
	switch state {
	case 'n':
		p.counts = c
		return at, false
	case 'd':
		p.counts = c
		return len(packages), false
	case 'r':
		p.counts = c
		if at == len(packages) {
			return at, false
		}
		p.counts[cCrash]++
		record("CRASH %s (it ended the process or was stopped)", packages[at].Path)
		return at + 1, false
	}
	return 0, true
}
