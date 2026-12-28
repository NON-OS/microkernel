/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * java-test: the Java runtime of NONOS held to its first programs, run in
 * one VM from the directory the capsule placed its files in (runner.c):
 * `java -version` (the text VersionProps prints for it), Hello of
 * test/Hello.java against test/hello.expected, and the jtreg tier 1 runs
 * of test/jtreg-tier1.txt (Jtreg.java). `java-test` starts from the first
 * case, `java-test N` from case N, `java-test resume` from the place the
 * last run left (Place.java). Records, in the format of ocaml-test and
 * kotlin-test: RUN N NAME, then PASS NAME or FAIL NAME (WHY); CRASH NAME on
 * a resume, for a case that ended the process or was stopped; BATCH where a
 * batch stops; and a final SUMMARY. The place lives under /tmp, or the
 * directory JAVA_TEST_ROOT names; JAVA_TEST_BATCH is the seconds a batch
 * runs.
 */
package nonos.javatest;

import java.io.File;
import java.io.IOException;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.List;

public final class JavaTest {
    static final long BATCH_SECONDS = 240;

    public static void main(String[] args) {
        System.exit(run(args));
    }

    static int run(String[] args) {
        String root = env("JAVA_TEST_ROOT", "/tmp");
        long batch = BATCH_SECONDS;
        try {
            batch = Math.max(0, Long.parseLong(env("JAVA_TEST_BATCH", "" + BATCH_SECONDS)));
        } catch (NumberFormatException e) {
            batch = BATCH_SECONDS;
        }
        List<Case> cases;
        try {
            cases = Cases.all(Path.of("").toAbsolutePath());
        } catch (IOException e) {
            Place.record("java-test: the case list does not read: " + e.getMessage());
            return 2;
        }
        HashSet<String> names = new HashSet<>();
        for (Case c : cases) {
            if (!names.add(c.name())) {
                Place.record("java-test: two cases share the name " + c.name());
                return 2;
            }
        }
        Place place = new Place(new File(root, "java-test.at"));
        File done = new File(root, "java-test.done");
        boolean resuming = args.length == 1 && args[0].equals("resume");
        if (resuming && done.exists()) {
            // The summary the mark keeps, said again: the run that said it may
            // have ended past its share of the serial console.
            Place.record(kept(done));
            return 0;
        }
        int from = resuming ? place.resume(cases) : start(args, cases.size(), done);
        if (from < 0) return 2;
        long began = System.nanoTime();
        for (int i = from; i < cases.size(); i++) {
            String name = cases.get(i).name();
            /* The place already reads `i n`: the last case marked it on its end. */
            if (i > from && (System.nanoTime() - began) / 1_000_000_000L >= batch) {
                Place.record("BATCH stops before " + i + " " + name + ": run java-test resume");
                return 0;
            }
            Place.record("RUN " + i + " " + name);
            place.mark(i, 'r');
            String[] verdict = Case.verdict(cases.get(i));
            place.counts[verdict[0] == null ? Place.PASS : Place.FAIL]++;
            /* The verdict is kept before it is printed: a stop between the
             * two leaves the case without a record, never charged twice. */
            place.mark(i + 1, 'n');
            Place.record(verdict[0] == null ? "PASS " + name + verdict[1] : "FAIL " + name + " (" + verdict[0] + ")");
        }
        int[] c = place.counts;
        String summary = "SUMMARY total " + cases.size() + " pass " + c[Place.PASS] + " fail " + c[Place.FAIL]
            + " crash " + c[Place.CRASH] + " timeout 0 skip 0";
        Place.record(summary);
        place.mark(cases.size(), 'd');
        try {
            java.nio.file.Files.writeString(done.toPath(), summary + "\n");
        } catch (IOException e) {
            Place.record("DONE mark not written: " + done);
        }
        return c[Place.FAIL] + c[Place.CRASH] != 0 ? 1 : 0;
    }

    /* The case to start from, or -1 once the refusal is recorded. */
    static int start(String[] args, int size, File done) {
        int n = -1;
        if (args.length == 0) {
            n = 0;
        } else if (args.length == 1 && args[0].matches("[0-9]{1,9}")) {
            n = Integer.parseInt(args[0]);
        }
        /* N one past the last case runs none and gives the summary. */
        if (n < 0 || n > size) {
            Place.record("java-test: usage: java-test [resume | N], N from 0 to " + size);
            return -1;
        }
        /* A new run: the done mark of an earlier one no longer holds. */
        if (done.exists() && !done.delete()) {
            Place.record("java-test: could not clear " + done);
            return -1;
        }
        return n;
    }

    static String env(String name, String otherwise) {
        String v = System.getenv(name);
        return v == null || v.isEmpty() ? otherwise : v;
    }

    /** The SUMMARY line the done mark keeps, or, for a mark that keeps none,
     *  that the run is complete. */
    static String kept(File done) {
        try {
            String line = java.nio.file.Files.readString(done.toPath()).split("\n", 2)[0];
            if (line.startsWith("SUMMARY total ")) return line;
        } catch (IOException e) {
            // An unreadable mark says no more than an empty one.
        }
        return "SUMMARY already complete in this boot";
    }
}
