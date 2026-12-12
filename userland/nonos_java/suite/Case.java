/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case of java-test, the verdict the runner records for it, and the
 * capture of what a case prints. A check that does not hold throws Failed
 * with what was seen and what was wanted, the reason of a FAIL.
 */
package nonos.javatest;

import java.io.ByteArrayOutputStream;
import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;
import java.nio.charset.StandardCharsets;

interface Case {
    String name();

    /* Null, or a note the PASS record carries; throws when the case fails. */
    String run() throws Throwable;

    final class Failed extends Exception {
        private static final long serialVersionUID = 1L;

        Failed(String why) {
            super(why);
        }
    }

    interface Body {
        void run() throws Throwable;
    }

    /* {null, " (NOTE)" or ""} for a pass, {WHY, null} for a failure, WHY on
     * one line. */
    static String[] verdict(Case c) {
        try {
            String note = c.run();
            return new String[] {null, note == null ? "" : " (" + oneLine(note) + ")"};
        } catch (Failed f) {
            return new String[] {oneLine(f.getMessage()), null};
        } catch (Throwable t) {
            return new String[] {describe(t), null};
        }
    }

    static String describe(Throwable t) {
        Throwable cause = t instanceof InvocationTargetException && t.getCause() != null ? t.getCause() : t;
        return oneLine(cause.getClass().getName() + ": " + cause.getMessage());
    }

    static String oneLine(String s) {
        return s == null ? "failed" : s.replace('\n', ' ').replace('\r', ' ');
    }

    /* What `body` prints on System.out, or on System.err with `err`, as
     * UTF-8 text. */
    static String capture(boolean err, Body body) throws Throwable {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        PrintStream was = err ? System.err : System.out;
        PrintStream to = new PrintStream(bytes, true, StandardCharsets.UTF_8);
        if (err) System.setErr(to); else System.setOut(to);
        try {
            body.run();
        } finally {
            to.flush();
            if (err) System.setErr(was); else System.setOut(was);
        }
        return bytes.toString(StandardCharsets.UTF_8);
    }
}
