/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The place of the run, kept in a file so a later `java-test resume` goes
 * on from it: the index of a case, its state (r running, n next, d done)
 * and the counts of pass, fail and crash so far, in the format of the place
 * file of lua-test (userland/nonos_lua/suite/place.h) and kotlin-test
 * (userland/nonos_kotlin/suite/Place.kt). The records go to the standard
 * output the VM started with, whatever a case makes of System.out.
 */
package nonos.javatest;

import java.io.File;
import java.io.IOException;
import java.io.PrintStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.List;
import java.util.Locale;

final class Place {
    static final int PASS = 0;
    static final int FAIL = 1;
    static final int CRASH = 2;
    private static final PrintStream OUT = System.out;

    final int[] counts = new int[3];
    private final File at;
    private RandomAccessFile file;

    Place(File at) {
        this.at = at;
    }

    /* Every mark has the same width, so each one replaces the last in place. */
    void mark(int i, char state) {
        String line = String.format(Locale.ROOT, "%6d %c %6d %6d %6d\n",
            i, state, counts[PASS], counts[FAIL], counts[CRASH]);
        try {
            if (file == null) file = new RandomAccessFile(at, "rw");
            file.seek(0);
            file.write(line.getBytes(StandardCharsets.US_ASCII));
            file.getFD().sync();
        } catch (IOException e) {
            record("MARK " + i + " " + state + " not written: " + e.getMessage());
        }
    }

    /* Where the last run left off: the case to start from. A case found
     * running there ended the process or was stopped and is charged as a
     * crash. No readable mark starts from the first case. */
    int resume(List<Case> cases) {
        String[] w;
        try {
            w = Files.readString(at.toPath(), StandardCharsets.US_ASCII).trim().split("\\s+");
        } catch (IOException e) {
            return 0;
        }
        int n = cases.size();
        int[] v = new int[4];
        if (w.length != 5 || w[1].length() != 1 || "rnd".indexOf(w[1].charAt(0)) < 0) return 0;
        for (int k = 0; k < 4; k++) {
            if (!w[k == 0 ? 0 : k + 1].matches("[0-9]{1,9}")) return 0;
            v[k] = Integer.parseInt(w[k == 0 ? 0 : k + 1]);
        }
        if (v[0] > n) return 0;
        System.arraycopy(v, 1, counts, 0, 3);
        switch (w[1].charAt(0)) {
            case 'n':
                return v[0];
            case 'd':
                return n;
            default:
                if (v[0] < n) {
                    counts[CRASH]++;
                    record("CRASH " + cases.get(v[0]).name() + " (it ended the process or was stopped)");
                }
                return Math.min(v[0] + 1, n);
        }
    }

    /* One record line, flushed at once, so the output of a case never holds
     * one back. */
    static void record(String line) {
        OUT.println(line);
        OUT.flush();
    }
}
