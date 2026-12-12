/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The cases of java-test, in order: version, hello, then one for each run
 * line of jtreg/cases.txt under the directory of the run (a copy of
 * test/jtreg-tier1.txt, `run PATH CLASS [ARG...]`). A jtreg case is named
 * jtreg/PATH, and jtreg/PATH#K for the K-th run of a test run more than
 * once.
 */
package nonos.javatest;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

final class Cases {
    private Cases() {
    }

    static List<Case> all(Path dir) throws IOException {
        List<Case> out = new ArrayList<>();
        out.add(new Simple("version", Cases::version));
        out.add(new Simple("hello", () -> hello(dir)));
        List<String[]> runs = new ArrayList<>();
        Map<String, Integer> times = new HashMap<>();
        for (String line : Files.readAllLines(dir.resolve("jtreg/cases.txt"), StandardCharsets.UTF_8)) {
            String[] w = line.trim().split("\\s+");
            if (w.length == 0 || !w[0].equals("run")) continue;
            if (w.length < 3) throw new IOException("a run line names no class: " + line);
            runs.add(w);
            times.merge(w[1], 1, Integer::sum);
        }
        Map<String, Integer> seen = new HashMap<>();
        for (String[] w : runs) {
            int k = seen.merge(w[1], 1, Integer::sum);
            String name = "jtreg/" + w[1] + (times.get(w[1]) > 1 ? "#" + k : "");
            out.add(new Jtreg(name, dir, w[1], w[2], Arrays.copyOfRange(w, 3, w.length)));
        }
        return out;
    }

    /* What `java -version` prints on standard error, by the method the
     * launcher calls for it (VersionProps.print(true), reached through
     * --add-opens java.base/java.lang, which runner.c gives). */
    static String version() throws Throwable {
        Method print = Class.forName("java.lang.VersionProps").getDeclaredMethod("print", boolean.class);
        print.setAccessible(true);
        String[] lines = Case.capture(true, () -> print.invoke(null, true)).split("\n");
        if (lines.length != 3) throw new Case.Failed("printed " + lines.length + " lines, wanted 3");
        String feature = "" + Runtime.version().feature();
        holds(lines[0].startsWith("openjdk version \"" + feature), lines[0]);
        holds(lines[1].startsWith("OpenJDK Runtime Environment (build " + feature), lines[1]);
        holds(lines[2].startsWith("OpenJDK 64-Bit ") && lines[2].contains(" VM (build " + feature), lines[2]);
        return System.getProperty("java.vm.name") + ", " + System.getProperty("java.vm.info");
    }

    /* Hello of hello.jar, its output held to hello.expected byte for byte. */
    static String hello(Path dir) throws Throwable {
        Method main = Class.forName("Hello").getMethod("main", String[].class);
        String got = Case.capture(false, () -> main.invoke(null, (Object) new String[0]));
        String want = Files.readString(dir.resolve("hello.expected"), StandardCharsets.UTF_8);
        if (!got.equals(want)) {
            String[] g = got.split("\n", -1);
            String[] w = want.split("\n", -1);
            int i = 0;
            while (i < g.length && i < w.length && g[i].equals(w[i])) i++;
            throw new Case.Failed("line " + (i + 1) + " differs from hello.expected: got <"
                + (i < g.length ? g[i] : "") + ">, wanted <" + (i < w.length ? w[i] : "") + ">");
        }
        return null;
    }

    static void holds(boolean condition, String line) throws Case.Failed {
        if (!condition) throw new Case.Failed("unexpected line <" + line + ">");
    }

    interface Note {
        String run() throws Throwable;
    }

    record Simple(String name, Note note) implements Case {
        public String run() throws Throwable {
            return note.run();
        }
    }
}
